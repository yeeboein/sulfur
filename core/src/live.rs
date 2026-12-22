//! Talks to the running desktop over D-Bus, so changes show up straight away.

use anyhow::Result;

#[cfg(unix)]
mod bus {
    use anyhow::{Context as _, Result};
    use std::{collections::HashMap, sync::OnceLock};
    use zbus::blocking::Connection;

    pub fn session() -> Result<&'static Connection> {
        static BUS: OnceLock<Option<Connection>> = OnceLock::new();
        BUS.get_or_init(|| {
            let builder = zbus::blocking::connection::Builder::session().ok()?;
            builder.method_timeout(std::time::Duration::from_secs(20)).build().ok()
        }).as_ref().context("There's no desktop session to talk to")
    }

    pub fn eval(script: &str) -> Result<String> {
        let reply = session()?
            .call_method(Some("org.kde.plasmashell"), "/PlasmaShell", Some("org.kde.PlasmaShell"), "evaluateScript", &(script,))
            .context("Plasma didn't accept the change")?;
        Ok(reply.body().deserialize::<String>()?.trim().to_owned())
    }

    pub fn call(service: &str, path: &str, interface: &str, method: &str) -> Result<()> {
        session()?.call_method(Some(service), path, Some(interface), method, &())?;
        Ok(())
    }

    pub fn call_str(service: &str, path: &str, interface: &str, method: &str, arg: &str) -> Result<()> {
        session()?.call_method(Some(service), path, Some(interface), method, &(arg,))?;
        Ok(())
    }

    /// What `kwriteconfig6 --notify` sends, so running apps re-read the key.
    pub fn config_changed(file: &str, group: &str, key: &str) -> Result<()> {
        let changes = HashMap::from([(group.replace('/', "\x1d"), vec![key.as_bytes().to_vec()])]);
        session()?.emit_signal(None::<&str>, format!("/{file}"), "org.kde.kconfig.notify", "ConfigChanged", &(changes,))?;
        Ok(())
    }

    pub fn global_settings(change: i32, arg: i32) -> Result<()> {
        session()?.emit_signal(None::<&str>, "/KGlobalSettings", "org.kde.KGlobalSettings", "notifyChange", &(change, arg))?;
        Ok(())
    }

    pub fn icons_changed() -> Result<()> {
        for group in 0..6i32 {
            session()?.emit_signal(None::<&str>, "/KIconLoader", "org.kde.KIconLoader", "iconChanged", &(group,))?;
        }
        Ok(())
    }

    pub fn keyboard_changed() -> Result<()> {
        session()?.emit_signal(None::<&str>, "/Layouts", "org.kde.keyboard", "reloadConfig", &())?;
        Ok(())
    }

    const ACCEL: (&str, &str, &str) = ("org.kde.kglobalaccel", "/kglobalaccel", "org.kde.KGlobalAccel");

    pub fn shortcut(component: &str, action: &str) -> Result<Vec<i32>> {
        let id = vec![component, action, "", ""];
        let reply = session()?.call_method(Some(ACCEL.0), ACCEL.1, Some(ACCEL.2), "shortcutKeys", &(id,))?;
        let keys: Vec<(Vec<i32>,)> = reply.body().deserialize()?;
        Ok(keys.iter().filter_map(|k| k.0.first().copied()).filter(|k| *k != 0).collect())
    }

    pub fn set_shortcut(component: &str, action: &str, keys: &[i32]) -> Result<()> {
        let id = vec![component, action, "", ""];
        let keys: Vec<(Vec<i32>,)> = keys.iter().map(|k| (vec![*k, 0, 0, 0],)).collect();
        session()?.call_method(Some(ACCEL.0), ACCEL.1, Some(ACCEL.2), "setForeignShortcutKeys", &(id, keys.clone()))?;
        // Actions of programs that never ran are ignored without an error.
        anyhow::ensure!(keys.is_empty() || !shortcut(component, action)?.is_empty(), "The part of Plasma this shortcut belongs to isn't running");
        Ok(())
    }

    /// Who already uses this key combination? Returns (component, action, friendly name).
    pub fn shortcut_owner(key: i32) -> Result<Option<(String, String, String)>> {
        let reply = session()?.call_method(Some(ACCEL.0), ACCEL.1, Some(ACCEL.2), "actionList", &((vec![key, 0, 0, 0],),))?;
        let id: Vec<String> = reply.body().deserialize()?;
        Ok(match &id[..] {
            [component, action, _, friendly, ..] if !action.is_empty() => {
                Some((component.clone(), action.clone(), friendly.clone()))
            }
            _ => None,
        })
    }
}

#[cfg(not(unix))]
mod bus {
    use anyhow::{bail, Result};
    const NO: &str = "This only works on Linux";
    pub fn eval(_: &str) -> Result<String> { bail!(NO) }
    pub fn call(_: &str, _: &str, _: &str, _: &str) -> Result<()> { bail!(NO) }
    pub fn call_str(_: &str, _: &str, _: &str, _: &str, _: &str) -> Result<()> { bail!(NO) }
    pub fn config_changed(_: &str, _: &str, _: &str) -> Result<()> { bail!(NO) }
    pub fn global_settings(_: i32, _: i32) -> Result<()> { bail!(NO) }
    pub fn icons_changed() -> Result<()> { bail!(NO) }
    pub fn keyboard_changed() -> Result<()> { bail!(NO) }
    pub fn shortcut(_: &str, _: &str) -> Result<Vec<i32>> { bail!(NO) }
    pub fn set_shortcut(_: &str, _: &str, _: &[i32]) -> Result<()> { bail!(NO) }
    pub fn shortcut_owner(_: i32) -> Result<Option<(String, String, String)>> { bail!(NO) }
}

pub use bus::*;

/// Which hooks a change to this config key needs.
pub fn hooks_for(file: &str, group: &str, key: &str) -> Vec<String> {
    let mut hooks = vec![];
    match file {
        "kwinrc" | "breezerc" => {
            hooks.push("kwin".to_owned());
            if let Some(effect) = group.strip_prefix("Effect-") {
                hooks.push(format!("effect:{effect}"));
            }
            if let Some(effect) = key.strip_suffix("Enabled").filter(|_| file == "kwinrc" && group == "Plugins") {
                hooks.push(format!("load:{effect}"));
            }
            if file == "breezerc" {
                hooks.push("style".into());
            }
        }
        "kdeglobals" => match (group, key) {
            ("Icons", _) => hooks.push("icons".into()),
            ("General", k) if k.to_lowercase().contains("font") || k == "fixed" => hooks.push("fonts".into()),
            ("WM", "activeFont") => hooks.extend(["fonts".into(), "kwin".into()]),
            ("KDE", "AnimationDurationFactor") => hooks.extend(["kwin".into(), "settings".into()]),
            ("KDE" | "Toolbar style", _) => hooks.extend(["style".into(), "settings".into()]),
            _ => {}
        },
        "powerdevilrc" => hooks.push("powerdevil".into()),
        "kscreenlockerrc" => hooks.push("locker".into()),
        "kaccessrc" => hooks.push("kaccess".into()),
        "kxkbrc" => hooks.push("keyboard".into()),
        _ => {}
    }
    hooks
}

/// Tells the desktop to pick up a change. Failures only mean it shows after logging in again.
pub fn run_hook(ctx: &crate::Context, hook: &str) -> Result<()> {
    if let Some(effect) = hook.strip_prefix("effect:") {
        return call_str("org.kde.KWin", "/Effects", "org.kde.kwin.Effects", "reconfigureEffect", effect);
    }
    // KWin loads effects that were switched on by itself, but keeps ones that were switched off.
    if let Some(effect) = hook.strip_prefix("load:") {
        let wanted = crate::ini::Ini::load(&ctx.config.join("kwinrc"))?.get("Plugins", &format!("{effect}Enabled"));
        let load = |method| call_str("org.kde.KWin", "/Effects", "org.kde.kwin.Effects", method, effect);
        return match wanted.as_deref() {
            Some("true") => load("loadEffect"),
            Some(_) => load("unloadEffect"),
            // Back to the default, which only KWin knows: it loads it again if it should be on.
            None => load("unloadEffect").and_then(|()| run_hook(ctx, "kwin")),
        };
    }
    match hook {
        "kwin" => call("org.kde.KWin", "/KWin", "org.kde.KWin", "reconfigure"),
        "icons" => icons_changed(),
        "palette" => global_settings(0, 0),
        "fonts" => global_settings(1, 0),
        "style" => global_settings(2, 0),
        "settings" => (0..8).try_for_each(|category| global_settings(3, category)),
        "powerdevil" => {
            let (service, path) = ("org.kde.Solid.PowerManagement", "/org/kde/Solid/PowerManagement");
            call(service, path, service, "reparseConfiguration")?;
            call(service, path, service, "refreshStatus")
        }
        "locker" => call("org.kde.screensaver", "/ScreenSaver", "org.kde.screensaver", "configure"),
        "keyboard" => keyboard_changed(),
        "kaccess" => ctx.run("systemctl", &["--user", "try-restart", "plasma-kaccess.service"]).map(drop),
        "baloo" => {
            let setting = crate::target::Target::parse("kconfig:baloofilerc#Basic Settings#Indexing-Enabled")?;
            let value = setting.read(ctx, None)?;
            let on = value.as_deref().is_none_or(|v| v == "true");
            // Not `ctx.run`: the indexer it starts would keep the output pipe open for ever.
            let null = std::process::Stdio::null;
            std::process::Command::new("balooctl6").arg(if on { "enable" } else { "disable" }).stdin(null()).stdout(null()).stderr(null()).status()?;
            // It writes the setting out even when it's at its default.
            if value.is_none() { setting.write(ctx, None, None, "") } else { Ok(()) }
        }
        other => anyhow::bail!("unknown hook {other}"),
    }
}
