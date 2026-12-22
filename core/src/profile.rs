//! Saved looks and setups that can be switched, exported and shared.

use anyhow::{bail, ensure, Context as _, Result};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

use crate::catalog::{Kind, Scope};
use crate::context::Context;
use crate::engine::{Applied, Change, Engine};
use crate::history;
use crate::ini::write_atomic;
use crate::target::Target;
use crate::value;

const VERSION: u32 = 1;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Profile {
    pub sulfur_profile: u32,
    pub name: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub created: u64,
    /// Which categories it covers. Everything else is left alone when switching.
    pub categories: Vec<String>,
    pub settings: Vec<Change>,
}

/// What importing or switching would do, for the user to agree to first.
#[derive(Debug, Default, Serialize)]
pub struct Plan {
    #[serde(skip)]
    pub changes: Vec<Change>,
    pub count: usize,
    /// Left out, and why.
    pub skipped: Vec<String>,
    /// Would run commands, so they need separate agreement.
    pub commands: Vec<String>,
}

fn dir(ctx: &Context) -> PathBuf {
    ctx.state_dir().join("profiles")
}

fn slug(name: &str) -> Result<String> {
    let s: String = name.trim().to_lowercase().chars().map(|c| if c.is_alphanumeric() { c } else { '-' }).collect();
    let s = s.trim_matches('-').to_owned();
    ensure!(!s.is_empty() && s.len() <= 100, "Give the profile a name");
    Ok(s)
}

fn path(ctx: &Context, name: &str) -> Result<PathBuf> {
    Ok(dir(ctx).join(slug(name)? + ".json"))
}

pub fn parse(text: &str) -> Result<Profile> {
    let p: Profile = serde_json::from_str(text).context("This isn't a Sulfur profile")?;
    ensure!(p.sulfur_profile <= VERSION, "This profile was made by a newer version of Sulfur");
    slug(&p.name)?;
    Ok(p)
}

pub fn list(ctx: &Context) -> Vec<Profile> {
    let mut out: Vec<Profile> = std::fs::read_dir(dir(ctx))
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|e| parse(&std::fs::read_to_string(e.path()).ok()?).ok())
        .collect();
    out.sort_by_key(|p| p.name.to_lowercase());
    out
}

pub fn load(ctx: &Context, name: &str) -> Result<Profile> {
    let text = std::fs::read_to_string(path(ctx, name)?).with_context(|| format!("There's no profile called \"{name}\""))?;
    parse(&text)
}

pub fn store(ctx: &Context, profile: &Profile) -> Result<()> {
    write_atomic(&path(ctx, &profile.name)?, &serde_json::to_string_pretty(profile)?)
}

pub fn delete(ctx: &Context, name: &str) -> Result<()> {
    std::fs::remove_file(path(ctx, name)?).with_context(|| format!("Couldn't delete \"{name}\""))
}

pub fn export(ctx: &Context, name: &str, to: &Path) -> Result<()> {
    write_atomic(to, &serde_json::to_string_pretty(&load(ctx, name)?)?)
}

/// Records the current state of the chosen categories, including what isn't set.
pub fn capture(engine: &Engine, name: &str, description: &str, categories: &[String]) -> Result<Profile> {
    ensure!(!categories.is_empty(), "Choose at least one category");
    let mut settings = vec![];
    for tool in engine.catalog.tools.iter().filter(|t| categories.contains(&t.category) && !t.root) {
        let scopes: Vec<Option<String>> = match tool.scope {
            None => vec![None],
            Some(Scope::Power) => ["AC", "Battery", "LowBattery"].map(|s| Some(s.to_owned())).into(),
            Some(Scope::Panel) => (0..panel_count(engine.ctx)).map(|n| Some(n.to_string())).collect(),
        };
        for scope in scopes {
            for opt in tool.options.iter().filter(|o| o.kind != Kind::Action) {
                let target = Target::parse(&opt.target)?;
                // Widgets that aren't there and programs that aren't installed are simply not part of it.
                let Ok(raw) = target.read(engine.ctx, scope.as_deref()) else { continue };
                let shown = raw.map(|r| value::decode(opt, &r));
                if shown.as_ref().is_some_and(|v| value::check(opt, v).is_err()) {
                    continue;
                }
                settings.push(Change { tool: tool.id.clone(), option: opt.id.clone(), scope: scope.clone(), value: shown });
            }
        }
    }
    slug(name)?;
    Ok(Profile {
        sulfur_profile: VERSION,
        name: name.trim().to_owned(),
        description: description.trim().to_owned(),
        created: history::now(),
        categories: categories.to_vec(),
        settings,
    })
}

pub fn panel_count(ctx: &Context) -> usize {
    if !ctx.live {
        return 0;
    }
    crate::live::eval("print(panels().length)").ok().and_then(|n| n.parse().ok()).unwrap_or(0)
}

/// Works out what switching to a profile would change on this computer.
pub fn plan(engine: &Engine, profile: &Profile, allow_commands: bool) -> Plan {
    let mut plan = Plan::default();
    for s in &profile.settings {
        let Ok((tool, opt)) = engine.catalog.option(&s.tool, &s.option) else {
            plan.skipped.push(format!("{} / {}: not in this version of Sulfur", s.tool, s.option));
            continue;
        };
        let reason = (|| -> Result<Option<String>> {
            if tool.root {
                bail!("system settings aren't changed by profiles");
            }
            if let Some(problem) = engine.ctx.tool_problem(tool).or_else(|| engine.ctx.option_problem(opt)) {
                return Ok(Some(problem));
            }
            let Some(v) = &s.value else { return Ok(None) };
            value::check(opt, v)?;
            if opt.kind == Kind::Path && !v.is_empty() && !Path::new(v.trim_start_matches("file://")).exists() {
                bail!("the file isn't on this computer");
            }
            if opt.kind == Kind::Dynamic && engine.ctx.live && !v.is_empty() {
                let have = crate::choices::list(engine.ctx, &opt.source);
                ensure!(have.is_empty() || have.iter().any(|c| c.value == *v), "\"{v}\" isn't installed");
            }
            Ok(None)
        })();
        match reason {
            Err(e) => plan.skipped.push(format!("{}: {} ({e})", tool.name, opt.label)),
            Ok(Some(why)) => {
                if s.value.is_some() {
                    plan.skipped.push(format!("{}: {} ({why})", tool.name, opt.label));
                }
            }
            Ok(None) => {
                let Ok((now, is_set)) = engine.current(&s.tool, &s.option, s.scope.as_deref()) else { continue };
                if s.value.as_deref() == is_set.then_some(now.as_str()) {
                    continue;
                }
                if opt.runs_code && s.value.as_ref().is_some_and(|v| !v.is_empty()) {
                    plan.commands.push(format!("{}: {}", opt.label, s.value.as_deref().unwrap_or_default()));
                    if !allow_commands {
                        continue;
                    }
                }
                plan.changes.push(s.clone());
            }
        }
    }
    // A global theme sets many other things, so it has to go before the settings that refine it.
    let order = |c: &Change| match c.tool.as_str() {
        "global-theme" => 0,
        "color-scheme" => 1,
        _ => 2,
    };
    plan.changes.sort_by_key(order);
    plan.count = plan.changes.len();
    plan
}

pub fn switch(engine: &Engine, profile: &Profile, allow_commands: bool) -> Result<Applied> {
    let plan = plan(engine, profile, allow_commands);
    engine.apply(&plan.changes, &format!("Switched to {}", profile.name))
}
