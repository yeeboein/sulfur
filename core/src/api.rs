//! What the window can ask the engine to do. Everything goes in and out as JSON, which
//! keeps the Qt side tiny and lets this be tested without Qt.

use anyhow::{bail, Context as _, Result};
use serde::de::DeserializeOwned;
use serde_json::{json, Value};
use std::sync::Mutex;

use crate::catalog::Scope;
use crate::engine::Applied;
use crate::prefs::Prefs;
use crate::{choices, history, profile, search, Catalog, Change, Context, Engine};

/// Only one thing may change settings at a time.
static BUSY: Mutex<()> = Mutex::new(());

fn arg<T: DeserializeOwned>(args: &Value, name: &str) -> Result<T> {
    serde_json::from_value(args[name].clone()).with_context(|| format!("bad \"{name}\""))
}

fn local(path: &str) -> &str {
    path.strip_prefix("file://").unwrap_or(path)
}

pub fn call(ctx: &Context, method: &str, args: &Value) -> Result<Value> {
    let engine = Engine::new(ctx);
    let text = |name: &str| arg::<String>(args, name);
    let done = |a: Applied| -> Result<Value> { Ok(serde_json::to_value(a)?) };
    let changing = matches!(method, "apply" | "undo" | "restoreDefaults" | "restoreAll" | "switchProfile" | "saveProfile" | "importProfile" | "runAction");
    let _guard = changing.then(|| BUSY.lock().unwrap_or_else(|e| e.into_inner()));
    Ok(match method {
        "catalog" => serde_json::to_value(Catalog::get())?,
        "system" => json!({
            "plasma": ctx.plasma_version(),
            "session": ctx.session_type(),
            "live": ctx.live,
            "version": env!("CARGO_PKG_VERSION"),
            "problems": Catalog::get().tools.iter().filter_map(|t| Some((t.id.clone(), json!(ctx.tool_problem(t)?)))).collect::<serde_json::Map<_, _>>(),
        }),
        "search" => json!(search::search(Catalog::get(), &text("query")?).iter().map(|t| &t.id).collect::<Vec<_>>()),
        "tool" => tool_state(&engine, &text("tool")?, arg(args, "scope")?)?,
        "choices" => serde_json::to_value(choices::list(ctx, &text("source")?))?,
        "schemeColors" => json!(choices::scheme_colors(ctx, &text("name")?)),
        "preview" => serde_json::to_value(engine.preview(&arg::<Vec<Change>>(args, "changes")?)?)?,
        "apply" => done(engine.apply(&arg::<Vec<Change>>(args, "changes")?, &text("label")?)?)?,
        "undo" => done(engine.undo(arg(args, "id")?)?)?,
        "restoreDefaults" => done(engine.restore_defaults(engine.catalog.tool(&text("tool")?)?, arg::<Option<String>>(args, "scope")?.as_deref())?)?,
        "restoreAll" => done(engine.restore_original()?)?,
        "runAction" => {
            let (_, opt) = engine.catalog.option(&text("tool")?, &text("option")?)?;
            json!(engine.run_action(opt.target.strip_prefix("action:").context("not an action")?)?)
        }
        "history" => {
            let mut entries = history::load(ctx)?;
            entries.reverse();
            json!(entries.iter().map(|e| json!({
                "id": e.id, "time": e.time, "label": e.label, "undone": e.undone,
                "count": e.records.len(),
                "conflicts": if e.undone { vec![] } else { engine.conflicts(e) },
            })).collect::<Vec<_>>())
        }
        "profiles" => serde_json::to_value(profile::list(ctx).into_iter().map(|p| json!({
            "name": p.name, "description": p.description, "created": p.created, "categories": p.categories, "count": p.settings.iter().filter(|s| s.value.is_some()).count(),
        })).collect::<Vec<_>>())?,
        "saveProfile" => {
            let p = profile::capture(&engine, &text("name")?, &text("description")?, &arg::<Vec<String>>(args, "categories")?)?;
            profile::store(ctx, &p)?;
            json!(p.settings.len())
        }
        "planProfile" => serde_json::to_value(profile::plan(&engine, &profile::load(ctx, &text("name")?)?, arg(args, "commands")?))?,
        "switchProfile" => done(profile::switch(&engine, &profile::load(ctx, &text("name")?)?, arg(args, "commands")?)?)?,
        "deleteProfile" => json!(profile::delete(ctx, &text("name")?)?),
        "exportProfile" => json!(profile::export(ctx, &text("name")?, local(&text("path")?).as_ref())?),
        "importProfile" => {
            let p = profile::parse(&std::fs::read_to_string(local(&text("path")?)).context("Couldn't read that file")?)?;
            if profile::load(ctx, &p.name).is_ok() {
                bail!("You already have a profile called \"{}\"", p.name);
            }
            profile::store(ctx, &p)?;
            json!(p.name)
        }
        "prefs" => serde_json::to_value(Prefs::load(ctx))?,
        "favourite" | "visited" | "theme" => {
            let mut prefs = Prefs::load(ctx);
            match method {
                "favourite" => prefs.toggle_favourite(&text("tool")?),
                "visited" => prefs.visited(&text("tool")?),
                _ => prefs.theme = text("theme")?,
            }
            prefs.save(ctx)?;
            serde_json::to_value(prefs)?
        }
        other => bail!("unknown request {other}"),
    })
}

fn tool_state(engine: &Engine, id: &str, scope: Option<String>) -> Result<Value> {
    let tool = engine.catalog.tool(id)?;
    let scopes: Vec<Value> = match tool.scope {
        None => vec![],
        Some(Scope::Power) => [("AC", "Plugged in"), ("Battery", "On battery"), ("LowBattery", "Low battery")].map(|(v, l)| json!({"value": v, "label": l})).into(),
        Some(Scope::Panel) => (0..profile::panel_count(engine.ctx)).map(|n| json!({"value": n.to_string(), "label": format!("Panel {}", n + 1)})).collect(),
    };
    let scope = scope.or_else(|| scopes.first().and_then(|s| s["value"].as_str().map(str::to_owned)));
    let problem = engine.ctx.tool_problem(tool).or_else(|| (tool.scope.is_some() && scopes.is_empty()).then(|| "You don't have any panels".into()));
    let options: serde_json::Map<String, Value> = tool
        .options
        .iter()
        .map(|o| {
            let mut problem = problem.clone().or_else(|| engine.ctx.option_problem(o));
            let (value, set) = if problem.is_some() || o.kind == crate::Kind::Action {
                (o.default.clone(), false)
            } else {
                engine.current(id, &o.id, scope.as_deref()).unwrap_or_else(|e| {
                    problem = Some(format!("{e:#}"));
                    (o.default.clone(), false)
                })
            };
            (o.id.clone(), json!({"value": value, "set": set, "problem": problem}))
        })
        .collect();
    Ok(json!({"tool": id, "scope": scope, "scopes": scopes, "problem": problem, "options": options}))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_whole_visit() {
        let dir = tempfile::tempdir().unwrap();
        let ctx = Context::sandbox(dir.path());
        let ok = |m: &str, a: Value| call(&ctx, m, &a).unwrap_or_else(|e| panic!("{m}: {e:#}"));
        assert_eq!(ok("search", json!({"query": "blur"}))[0], "blur");
        let changes = json!([{"tool": "blur", "option": "strength", "value": "4"}]);
        assert_eq!(ok("preview", json!({"changes": changes}))[0]["before"], "15");
        let id = ok("apply", json!({"changes": changes, "label": "Blur"}))["id"].clone();
        let state = ok("tool", json!({"tool": "blur", "scope": null}));
        assert_eq!(state["options"]["strength"], json!({"value": "4", "set": true, "problem": null}));
        assert_eq!(ok("history", json!({}))[0]["count"], 1);
        ok("undo", json!({"id": id}));
        assert_eq!(ok("favourite", json!({"tool": "blur"}))["favourites"], json!(["blur"]));
        assert_eq!(ok("tool", json!({"tool": "sleep", "scope": null}))["scope"], "AC");
        assert!(call(&ctx, "nope", &json!({})).is_err());
    }
}
