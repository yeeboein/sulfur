//! Applies and undoes every option that lives in a file, in a throwaway home folder.

use std::{collections::BTreeMap, fs, path::Path};
use sulfur_core::{
    engine::{HelperRequest, RawChange},
    history, profile,
    target::Target,
    Catalog, Change, Context, Engine, Kind, Opt, Scope, Tool,
};

/// Some valid value that isn't the default.
fn sample(opt: &Opt) -> String {
    match opt.kind {
        Kind::Bool => (opt.default != "true").to_string(),
        Kind::Int | Kind::Float => {
            let max = opt.max.unwrap();
            if opt.default.parse::<f64>() == Ok(max) { opt.min.unwrap() } else { max }.to_string()
        }
        Kind::Enum => opt.choices.iter().find(|c| c.value != opt.default).unwrap().value.clone(),
        Kind::Color => "#12ab9f".into(),
        Kind::Font => "DejaVu Sans,13,-1,5,400,0,0,0,0,0,0,0,0,0,0,1".into(),
        Kind::Path => "/tmp/picture.png".into(),
        Kind::Keys => "Meta+F9".into(),
        Kind::Dynamic if opt.source == "decorations" => "org.kde.kwin.aurorae|__aurorae__svg__Demo".into(),
        Kind::Dynamic | Kind::Text => match opt.pattern.as_deref() {
            Some("resolution") => "1920x1080",
            Some("buttons") => "XIA",
            Some("size") => "500M",
            Some("kernel") => "quiet loglevel=3",
            _ => "demo",
        }
        .into(),
        Kind::Action => unreachable!(),
    }
}

/// Can this be tested without Plasma or systemd?
fn file_based(target: &Target) -> bool {
    match target {
        Target::KConfig { .. } | Target::Konsole { .. } | Target::Shell(_) | Target::Env(_) | Target::FontConfig(_) => true,
        Target::Program(n) => n.starts_with("xkb-") || n.ends_with("-effect") || ["window-decoration", "default-browser"].contains(&n.as_str()),
        _ => false,
    }
}

fn scope_of(tool: &Tool) -> Option<String> {
    tool.scope.map(|s| if s == Scope::Power { "Battery".into() } else { "0".into() })
}

fn files(dir: &Path) -> BTreeMap<String, String> {
    let mut out = BTreeMap::new();
    let Ok(entries) = fs::read_dir(dir) else { return out };
    for e in entries.flatten() {
        if e.path().is_dir() {
            out.extend(files(&e.path()));
        } else {
            out.insert(e.path().display().to_string(), fs::read_to_string(e.path()).unwrap());
        }
    }
    out
}

fn sandbox() -> (tempfile::TempDir, Context) {
    let dir = tempfile::tempdir().unwrap();
    let ctx = Context::sandbox(dir.path());
    fs::create_dir_all(&ctx.config).unwrap();
    fs::write(ctx.home.join(".bashrc"), "# my bashrc\nalias x=y\n").unwrap();
    fs::write(ctx.config.join("kwinrc"), "# mine\n[Windows]\nPlacement=ZeroCornered\n\n[Plugins]\nblurEnabled=true\n").unwrap();
    fs::write(ctx.config.join("kdeglobals"), "[General]\nBrowser=x\n\n[KDE]\nSingleClick=false\n").unwrap();
    (dir, ctx)
}

fn set(tool: &str, option: &str, value: &str) -> Change {
    Change { tool: tool.into(), option: option.into(), scope: None, value: Some(value.into()) }
}

/// Split four ways so the parts run at the same time.
fn check_file_options(part: usize) {
    let (_dir, ctx) = sandbox();
    let engine = Engine::new(&ctx);
    let mut tested = 0;
    for tool in Catalog::get().tools.iter().skip(part).step_by(4) {
        for opt in tool.options.iter().filter(|o| o.kind != Kind::Action) {
            let target = Target::parse(&opt.target).unwrap();
            if !file_based(&target) {
                continue;
            }
            let name = format!("{}/{}", tool.id, opt.id);
            let before: Vec<_> = [files(&ctx.config), files(&ctx.home)].into();
            let (value, scope) = (sample(opt), scope_of(tool));
            let change = Change { tool: tool.id.clone(), option: opt.id.clone(), scope: scope.clone(), value: Some(value.clone()) };
            let id = engine.apply(&[change], &name).unwrap_or_else(|e| panic!("{name}: {e:#}")).id.unwrap_or_else(|| panic!("{name}: changed nothing"));
            assert_eq!(engine.current(&tool.id, &opt.id, scope.as_deref()).unwrap(), (value, true), "{name}");
            engine.undo(id).unwrap_or_else(|e| panic!("{name}: undo: {e:#}"));
            let strip = |m: BTreeMap<String, String>| m.into_iter().filter(|(k, _)| !k.contains("share")).collect::<BTreeMap<_, _>>();
            for (b, a) in before.into_iter().zip([files(&ctx.config), files(&ctx.home)]) {
                assert_eq!(strip(b), strip(a), "{name}: undo left something behind");
            }
            tested += 1;
        }
    }
    println!("{tested} options applied and undone");
    assert!(tested > 50, "only {tested}");
}

#[test]
fn every_file_option_applies_and_undoes_1() { check_file_options(0) }
#[test]
fn every_file_option_applies_and_undoes_2() { check_file_options(1) }
#[test]
fn every_file_option_applies_and_undoes_3() { check_file_options(2) }
#[test]
fn every_file_option_applies_and_undoes_4() { check_file_options(3) }

#[test]
fn every_system_file_option_applies_and_undoes() {
    let (_dir, ctx) = sandbox();
    let grub = ctx.system("/etc/default/grub");
    fs::create_dir_all(grub.parent().unwrap()).unwrap();
    let original = "GRUB_DEFAULT=0\nGRUB_TIMEOUT=5\nGRUB_CMDLINE_LINUX_DEFAULT=\"quiet splash\"\n";
    fs::write(&grub, original).unwrap();
    let engine = Engine::new(&ctx);
    let mut tested = 0;
    for tool in &Catalog::get().tools {
        for opt in &tool.options {
            let target = Target::parse(&opt.target).unwrap();
            if !matches!(target, Target::Sys { .. }) {
                continue;
            }
            let old = target.read(&ctx, None).unwrap();
            let raw = sulfur_core::value::encode(opt, &sample(opt)).unwrap();
            let request = |raw| HelperRequest {
                changes: vec![RawChange { tool: tool.id.clone(), option: opt.id.clone(), scope: None, raw }],
                action: None,
            };
            engine.handle_as_root(&request(Some(raw.clone()))).unwrap_or_else(|e| panic!("{}/{}: {e:#}", tool.id, opt.id));
            assert_eq!(target.read(&ctx, None).unwrap(), Some(raw), "{}/{}", tool.id, opt.id);
            engine.handle_as_root(&request(old.clone())).unwrap();
            assert_eq!(target.read(&ctx, None).unwrap(), old);
            tested += 1;
        }
    }
    assert!(tested > 25, "only {tested}");
    assert_eq!(fs::read_to_string(&grub).unwrap(), original);
    let left: Vec<_> = files(&ctx.root).into_keys().filter(|f| !f.contains("backups") && !f.ends_with("grub")).collect();
    assert!(left.is_empty(), "left behind: {left:?}");
}

#[test]
fn undoing_a_kernel_setting_reaches_the_running_kernel() {
    let (_dir, ctx) = sandbox();
    let running = ctx.system("/proc/sys/vm/swappiness");
    fs::create_dir_all(running.parent().unwrap()).unwrap();
    fs::write(&running, "60\n").unwrap();
    let target = Target::parse("sys:sysctl:/etc/sysctl.d/99-sulfur.conf#vm.swappiness").unwrap();
    target.write(&ctx, None, Some("10"), "").unwrap();
    fs::write(&running, "10\n").unwrap(); // what `sysctl -p` does
    target.write(&ctx, None, Some("20"), "").unwrap();
    target.write(&ctx, None, None, "").unwrap();
    assert_eq!(fs::read_to_string(&running).unwrap(), "60");
    assert!(!ctx.system("/etc/sysctl.d/99-sulfur.conf").exists());
}

#[test]
fn helper_refuses_anything_outside_the_catalogue() {
    let (_dir, ctx) = sandbox();
    let engine = Engine::new(&ctx);
    let ask = |tool: &str, option: &str, raw: &str| {
        engine.handle_as_root(&HelperRequest {
            changes: vec![RawChange { tool: tool.into(), option: option.into(), scope: None, raw: Some(raw.into()) }],
            action: None,
        })
    };
    assert!(ask("nope", "x", "1").is_err(), "unknown tool");
    assert!(ask("blur", "strength", "5").is_err(), "a user setting must not be written as root");
    assert!(ask("kernel-options", "cmdline", "quiet\"; reboot; \"").is_err(), "shell code");
    assert!(ask("kernel-options", "cmdline", "$(reboot)").is_err(), "command substitution");
    assert!(ask("autologin", "user", "me\nSession=x").is_err(), "extra lines");
    assert!(ask("hostname", "name", "-bad").is_err(), "looks like a flag");
    let action = |a: &str| engine.handle_as_root(&HelperRequest { changes: vec![], action: Some(a.into()) });
    assert!(action("clear-thumbnails").is_err(), "user actions must not run as root");
    assert!(action("rm -rf /").is_err());
}

#[test]
fn a_failure_rolls_everything_back() {
    let (_dir, ctx) = sandbox();
    let engine = Engine::new(&ctx);
    let before = files(&ctx.config);
    // The second change needs a program that can't succeed here.
    let result = engine.apply(&[set("blur", "strength", "3"), set("plasma-style", "style", "sulfur-missing")], "test");
    assert!(result.is_err());
    assert_eq!(files(&ctx.config), before);
    assert!(history::load(&ctx).unwrap().is_empty());
}

#[test]
fn bad_values_never_reach_a_file() {
    let (_dir, ctx) = sandbox();
    let engine = Engine::new(&ctx);
    for bad in [
        set("blur", "strength", "99"),
        set("blur", "strength", "two"),
        set("accent-color", "color", "red"),
        set("window-focus", "policy", "Telepathy"),
        set("titlebar-buttons", "left", "M\n[Evil]"),
        set("terminal-editor", "editor", "vim; rm -rf ~"),
        set("screen-power", "dim", "true"), // needs a power state
    ] {
        assert!(engine.apply(&[bad.clone()], "bad").is_err(), "{bad:?}");
    }
}

#[test]
fn restore_original_goes_back_past_several_changes() {
    let (_dir, ctx) = sandbox();
    let engine = Engine::new(&ctx);
    let before = files(&ctx.config);
    for v in ["Centered", "Random", "UnderMouse"] {
        engine.apply(&[set("window-placement", "placement", v)], "step").unwrap();
    }
    engine.apply(&[set("blur", "enabled", "false"), set("prompt", "style", "full")], "more").unwrap();
    engine.restore_original().unwrap();
    assert_eq!(files(&ctx.config), before);
}

#[test]
fn restore_defaults_clears_one_tool_only() {
    let (_dir, ctx) = sandbox();
    let engine = Engine::new(&ctx);
    engine.apply(&[set("blur", "strength", "3"), set("wobbly-windows", "level", "2")], "x").unwrap();
    engine.restore_defaults(Catalog::get().tool("blur").unwrap(), None).unwrap();
    assert_eq!(engine.current("blur", "strength", None).unwrap(), ("15".into(), false));
    assert_eq!(engine.current("wobbly-windows", "level", None).unwrap(), ("2".into(), true));
}

#[test]
fn undoing_twice_is_refused_and_conflicts_are_spotted() {
    let (_dir, ctx) = sandbox();
    let engine = Engine::new(&ctx);
    let id = engine.apply(&[set("blur", "strength", "3")], "a").unwrap().id.unwrap();
    engine.apply(&[set("blur", "strength", "7")], "b").unwrap();
    let entry = history::load(&ctx).unwrap().into_iter().find(|e| e.id == id).unwrap();
    assert_eq!(engine.conflicts(&entry), ["Strength"]);
    engine.undo(id).unwrap();
    assert!(engine.undo(id).is_err());
}

#[test]
fn profiles_switch_exactly_and_travel() {
    let (_dir, ctx) = sandbox();
    let engine = Engine::new(&ctx);
    let categories = vec!["effects".to_owned(), "terminal".to_owned()];
    let plain = profile::capture(&engine, "Plain", "", &categories).unwrap();
    engine.apply(&[set("blur", "strength", "3"), set("terminal-editor", "editor", "nano"), set("window-snapping", "edge", "50")], "x").unwrap();
    let mine = profile::capture(&engine, "Mine", "", &categories).unwrap();
    profile::store(&ctx, &mine).unwrap();

    profile::switch(&engine, &plain, false).unwrap();
    assert!(!engine.current("blur", "strength", None).unwrap().1);
    assert_eq!(engine.current("window-snapping", "edge", None).unwrap().0, "50", "other categories stay as they are");

    // On another computer: commands need agreeing to, unknown tools are skipped.
    let (_dir2, ctx2) = sandbox();
    let engine2 = Engine::new(&ctx2);
    let mut shared = profile::parse(&serde_json::to_string(&mine).unwrap()).unwrap();
    shared.settings.push(set("from-the-future", "x", "1"));
    shared.settings.push(set("kernel-options", "cmdline", "quiet"));
    let plan = profile::plan(&engine2, &shared, false);
    assert_eq!(plan.commands, ["Editor: nano"]);
    assert_eq!(plan.skipped.len(), 2, "{:?}", plan.skipped);
    profile::switch(&engine2, &shared, false).unwrap();
    assert_eq!(engine2.current("blur", "strength", None).unwrap().0, "3");
    assert!(!engine2.current("terminal-editor", "editor", None).unwrap().1);
    assert!(profile::parse("{}").is_err());
}

#[test]
fn locked_settings_are_left_alone() {
    let (_dir, ctx) = sandbox();
    fs::create_dir_all(ctx.system("/etc/xdg")).unwrap();
    fs::write(ctx.system("/etc/xdg/kwinrc"), "[Effect-blur][$i]\nBlurStrength=2\n").unwrap();
    let engine = Engine::new(&ctx);
    assert_eq!(engine.current("blur", "strength", None).unwrap().0, "2");
    let error = engine.apply(&[set("blur", "strength", "9")], "x").unwrap_err().to_string();
    assert!(error.contains("administrator"), "{error}");
}
