//! Checks the tool catalogue itself: real settings, no duplicates, sensible defaults.

use std::collections::HashMap;
use sulfur_core::{catalog::schema, target::Target, Catalog, Kind, Risk};

fn options() -> impl Iterator<Item = (&'static sulfur_core::Tool, &'static sulfur_core::Opt, Target)> {
    Catalog::get().tools.iter().flat_map(|t| t.options.iter().map(move |o| (t, o, Target::parse(&o.target).unwrap())))
}

#[test]
fn every_kde_setting_exists() {
    let mut problems = vec![];
    for (tool, opt, target) in options() {
        let Some(key) = target.schema_key(tool.scope) else { continue };
        if key.contains("|@|") {
            continue; // a scripting property, checked against a live desktop instead
        }
        let place = format!("{}/{} ({key})", tool.id, opt.id);
        match (schema().get(&key), opt.unlisted.is_empty()) {
            (None, true) => problems.push(format!("{place}: KDE has no such setting")),
            (Some(_), false) => problems.push(format!("{place}: is listed, so drop `unlisted`")),
            (Some(entry), true) => {
                for c in opt.choices.iter().filter(|_| entry.kind == "enum" && !entry.choices.is_empty()) {
                    if !entry.choices.contains(&c.value) && c.value.parse::<i32>().is_err() {
                        problems.push(format!("{place}: KDE doesn't accept \"{}\"", c.value));
                    }
                }
                let Some(theirs) = entry.default.as_deref().filter(|d| !d.is_empty()) else { continue };
                let ours = sulfur_core::engine::fallback(opt);
                let same = match (theirs.parse::<f64>(), ours.parse::<f64>()) {
                    (Ok(a), Ok(b)) => (a - b).abs() < 1e-9,
                    _ => theirs.eq_ignore_ascii_case(&ours),
                };
                let simple = matches!(entry.kind.as_str(), "bool" | "int" | "uint" | "double" | "string") && !theirs.contains("::");
                if simple && !same && !(entry.kind == "bool" && theirs == "1" && ours == "true") {
                    problems.push(format!("{place}: KDE's default is \"{theirs}\", not \"{ours}\""));
                }
            }
            (None, false) => {}
        }
    }
    assert!(problems.is_empty(), "\n{}", problems.join("\n"));
}

#[test]
fn no_setting_appears_twice() {
    let mut seen: HashMap<&str, String> = HashMap::new();
    for (tool, opt, _) in options() {
        if let Some(other) = seen.insert(&opt.target, format!("{}/{}", tool.id, opt.id)) {
            panic!("{}/{} repeats {other}", tool.id, opt.id);
        }
    }
}

#[test]
fn names_and_text_are_complete() {
    let mut names = HashMap::new();
    for t in &Catalog::get().tools {
        assert!(names.insert(&t.name, &t.id).is_none(), "two tools are called {}", t.name);
        assert!(t.summary.len() > 15 && !t.summary.ends_with('.'), "{}: check the summary", t.id);
        assert!(!t.icon.is_empty() && !t.keywords.is_empty(), "{}: needs an icon and keywords", t.id);
        for o in &t.options {
            assert!(!o.label.is_empty(), "{}/{} needs a label", t.id, o.id);
        }
    }
    assert!(names.len() >= 100, "only {} tools", names.len());
}

#[test]
fn boot_changes_are_marked_dangerous() {
    for (tool, _, target) in options() {
        if let Target::Sys { path, .. } = &target {
            if path.contains("grub") {
                assert_eq!(tool.risk, Risk::Danger, "{}", tool.id);
            }
        }
    }
}

#[test]
fn free_text_that_runs_is_marked() {
    for (tool, opt, target) in options() {
        if matches!(target, Target::Env(_)) && opt.kind == Kind::Text {
            assert!(opt.runs_code, "{}/{}", tool.id, opt.id);
        }
    }
}

#[test]
fn actions_that_delete_for_good_ask_first() {
    // Thumbnails and Plasma's cache are made again when needed, so clearing them is harmless.
    let harmless = ["action:clear-thumbnails", "action:clear-plasma-cache"];
    for opt in Catalog::get().tools.iter().flat_map(|t| &t.options) {
        let deletes = (opt.target.starts_with("action:clear-") || opt.target.contains("vacuum")) && !harmless.contains(&opt.target.as_str());
        assert_eq!(opt.permanent, deletes, "{}", opt.target);
    }
}
