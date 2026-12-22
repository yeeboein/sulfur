//! Where a setting is stored, and how to read and write it.
//!
//! Tools name their storage with a short address:
//!
//! | Address | Stored in |
//! |---|---|
//! | `kconfig:kwinrc#Windows#Placement` | `~/.config/kwinrc`, group, key |
//! | `konsole:Appearance#ColorScheme` | the default Konsole profile |
//! | `applet:org.kde.plasma.digitalclock#Appearance#showDate` | every widget of that type |
//! | `panel:height` | one panel (tools with `scope = "panel"`) |
//! | `desktop:General#iconSize` | every desktop's icon view |
//! | `wallpaper:org.kde.image#General#Image` | every desktop's wallpaper |
//! | `shortcut:kwin#Window Maximize` | global shortcuts |
//! | `shell:aliases-ls` | Sulfur's own shell file, loaded by bash, zsh and fish |
//! | `env:NAME` | `~/.config/environment.d/90-sulfur.conf` |
//! | `fontconfig:hintstyle` | `~/.config/fontconfig/conf.d/90-sulfur.conf` |
//! | `gsettings:org.gnome.desktop.interface#gtk-enable-primary-paste` | GTK apps |
//! | `sys:shell:/etc/default/grub#GRUB_TIMEOUT` | a system file (admin) |
//! | `unit:bluetooth.service`, `userunit:…` | whether a service runs |
//! | `program:cursor-theme` | a program with its own setter (`program.rs`) |
//! | `action:clear-thumbnails` | nothing; a button (`action.rs`) |
//!
//! `{scope}` in a config address becomes the chosen power state.

use anyhow::{bail, ensure, Context as _, Result};
use std::path::PathBuf;

use crate::catalog::Scope;
use crate::context::Context;
use crate::ini::{write_atomic, Ini};
use crate::{live, program, shell, shortcut};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Format {
    /// KEY="value"
    Shell,
    /// key = value
    Sysctl,
    /// [Group] key=value
    Ini,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Target {
    KConfig { file: String, group: String, key: String },
    Konsole { group: String, key: String },
    Applet { plugins: Vec<String>, group: String, key: String },
    Panel(String),
    Desktop { group: String, key: String },
    Wallpaper { plugin: String, group: String, key: String },
    Shortcut { component: String, action: String },
    Shell(String),
    Env(String),
    FontConfig(String),
    GSettings { schema: String, key: String },
    Sys { format: Format, path: String, group: String, key: String },
    Unit { name: String, user: bool },
    Program(String),
    Action(String),
}

const FONT_FILE: &str = "fontconfig/conf.d/90-sulfur.conf";
/// As a group name: a property of the desktop itself, not a config key.
const PROPERTY: &str = "@";
const UNSET: &str = "__sulfur_unset__";
const ENV_FILE: &str = "environment.d/90-sulfur.conf";
/// Files Sulfur owns outright, removed again once they're empty.
const OWN_FILE: &str = "sulfur";

fn js(text: &str) -> String {
    serde_json::to_string(text).expect("strings always serialise")
}

impl Target {
    pub fn parse(text: &str) -> Result<Target> {
        let (scheme, rest) = text.split_once(':').context("target has no type")?;
        let parts: Vec<String> = rest.split('#').map(str::to_owned).collect();
        ensure!(parts.iter().all(|p| !p.is_empty()), "\"{text}\" has an empty part");
        let two = || -> Result<(String, String)> {
            ensure!(parts.len() == 2, "\"{text}\" should have 2 parts");
            Ok((parts[0].clone(), parts[1].clone()))
        };
        let three = || -> Result<(String, String, String)> {
            ensure!(parts.len() == 3, "\"{text}\" should have 3 parts");
            Ok((parts[0].clone(), parts[1].clone(), parts[2].clone()))
        };
        Ok(match scheme {
            "kconfig" => {
                let (file, group, key) = three()?;
                ensure!(!file.contains(".."), "bad file name");
                Target::KConfig { file, group, key }
            }
            "konsole" => two().map(|(group, key)| Target::Konsole { group, key })?,
            "applet" => {
                let (plugins, group, key) = three()?;
                Target::Applet { plugins: plugins.split(',').map(str::to_owned).collect(), group, key }
            }
            "panel" => Target::Panel(rest.to_owned()),
            "desktop" => two().map(|(group, key)| Target::Desktop { group, key })?,
            "wallpaper" => three().map(|(plugin, group, key)| Target::Wallpaper { plugin, group, key })?,
            "shortcut" => two().map(|(component, action)| Target::Shortcut { component, action })?,
            "shell" => Target::Shell(rest.to_owned()),
            "env" => Target::Env(rest.to_owned()),
            "fontconfig" => Target::FontConfig(rest.to_owned()),
            "gsettings" => two().map(|(schema, key)| Target::GSettings { schema, key })?,
            "sys" => {
                let (format, path) = parts[0].split_once(':').context("sys target needs a format")?;
                let format = match format {
                    "shell" => Format::Shell,
                    "sysctl" => Format::Sysctl,
                    "ini" => Format::Ini,
                    other => bail!("unknown format {other}"),
                };
                let (group, key) = match (&parts[1..], format) {
                    ([group, key], Format::Ini) => (group.clone(), key.clone()),
                    ([key], Format::Shell | Format::Sysctl) => (String::new(), key.clone()),
                    _ => bail!("\"{text}\" has the wrong number of parts"),
                };
                ensure!(path.starts_with('/') && !path.contains(".."), "system paths must be absolute");
                Target::Sys { format, path: path.to_owned(), group, key }
            }
            "unit" => Target::Unit { name: rest.to_owned(), user: false },
            "userunit" => Target::Unit { name: rest.to_owned(), user: true },
            "program" => {
                ensure!(program::exists(rest), "no program setter called {rest}");
                Target::Program(rest.to_owned())
            }
            "action" => {
                ensure!(crate::action::exists(rest), "no action called {rest}");
                Target::Action(rest.to_owned())
            }
            other => bail!("unknown target type {other}"),
        })
    }

    pub fn needs_root(&self) -> bool {
        match self {
            Target::Sys { .. } | Target::Unit { user: false, .. } => true,
            Target::Program(name) => program::needs_root(name),
            Target::Action(name) => crate::action::needs_root(name),
            _ => false,
        }
    }

    /// Needs a running Plasma session to read or write.
    pub fn needs_session(&self) -> bool {
        matches!(
            self,
            Target::Applet { .. } | Target::Panel(_) | Target::Desktop { .. } | Target::Wallpaper { .. } | Target::Shortcut { .. }
        )
    }

    /// The matching entry in KDE's published schema.
    pub fn schema_key(&self, scope: Option<Scope>) -> Option<String> {
        Some(match self {
            Target::KConfig { file, group, key } => {
                let group = if scope == Some(Scope::Power) { group.trim_start_matches("{scope}/") } else { group };
                format!("{file}|{group}|{key}")
            }
            Target::Applet { plugins, group, key } => format!("applet:{}|{group}|{key}", plugins.last()?),
            Target::Desktop { group, key } => format!("desktop|{group}|{key}"),
            Target::Wallpaper { plugin, group, key } => format!("wallpaper:{plugin}|{group}|{key}"),
            _ => return None,
        })
    }

    /// The file behind this setting, for backups and the change preview.
    pub fn file(&self, ctx: &Context) -> Option<PathBuf> {
        Some(match self {
            Target::KConfig { file, .. } => ctx.config.join(file),
            Target::Konsole { .. } => konsole_profile(ctx).ok()?.0,
            Target::Applet { .. } | Target::Desktop { .. } | Target::Wallpaper { .. } => {
                ctx.config.join("plasma-org.kde.plasma.desktop-appletsrc")
            }
            Target::Panel(_) => ctx.config.join("plasmashellrc"),
            Target::Shortcut { .. } => ctx.config.join("kglobalshortcutsrc"),
            Target::Shell(_) => shell::state_file(ctx),
            Target::Env(_) => ctx.config.join(ENV_FILE),
            Target::FontConfig(_) => ctx.config.join(FONT_FILE),
            Target::Sys { path, .. } => ctx.system(path),
            _ => return None,
        })
    }

    /// Human-readable location, shown in the review step.
    pub fn describe(&self, ctx: &Context, scope: Option<&str>) -> String {
        let file = self.file(ctx).map(|f| f.display().to_string()).unwrap_or_default();
        let file = match file.strip_prefix(&ctx.home.display().to_string()) {
            Some(rest) => format!("~{rest}"),
            None => file,
        };
        match self {
            Target::KConfig { group, key, .. } => format!("{file} [{}] {key}", in_scope(group, scope)),
            Target::Konsole { group, key } | Target::Desktop { group, key } => format!("{file} [{group}] {key}"),
            Target::Applet { plugins, key, .. } => format!("{} widget: {key}", plugins[0]),
            Target::Wallpaper { plugin, key, .. } => format!("{plugin} wallpaper: {key}"),
            Target::Panel(prop) => format!("Panel {}: {prop}", panel_index(scope).unwrap_or(0) + 1),
            Target::Shortcut { component, action } => format!("Shortcut: {component} / {action}"),
            Target::Shell(id) => format!("{file} {id}"),
            Target::Env(name) | Target::FontConfig(name) => format!("{file} {name}"),
            Target::GSettings { schema, key } => format!("{schema} {key}"),
            Target::Sys { group, key, .. } if group.is_empty() => format!("{file} {key}"),
            Target::Sys { group, key, .. } => format!("{file} [{group}] {key}"),
            Target::Unit { name, .. } => format!("Service {name}"),
            Target::Program(name) => program::describe(name).to_owned(),
            Target::Action(name) => name.clone(),
        }
    }

    /// The value set by this user (or in Sulfur's system file). `None` means not set.
    pub fn read(&self, ctx: &Context, scope: Option<&str>) -> Result<Option<String>> {
        Ok(match self {
            Target::KConfig { file, group, key } => Ini::load(&ctx.config.join(file))?.get(&in_scope(group, scope), key),
            Target::Konsole { group, key } => Ini::load(&konsole_profile(ctx)?.0)?.get(group, key),
            Target::Applet { plugins, group, key } => read_each(ctx, &applets(plugins, group), &format!("w.readConfig({},UNSET)", js(key)))?,
            Target::Desktop { group, key } if group == PROPERTY => read_each(ctx, DESKTOPS, &format!("w[{}]", js(key)))?,
            Target::Desktop { group, key } => read_each(ctx, DESKTOPS, &format!("(w.currentConfigGroup=[{}], w.readConfig({},UNSET))", js(group), js(key)))?,
            Target::Wallpaper { plugin, group, key } => read_each(
                ctx,
                DESKTOPS,
                &format!("(w.currentConfigGroup=['Wallpaper',{},{}], w.readConfig({},UNSET))", js(plugin), js(group), js(key)),
            )?,
            Target::Panel(prop) => session_value(
                ctx,
                &format!("var p=panels()[{}]; print(p ? p[{}] : null);", panel_index(scope)?, js(prop)),
            )?,
            Target::Shortcut { component, action } => Some(shortcut::format_list(&live::shortcut(component, action)?)),
            Target::Shell(id) => shell::read(ctx, id)?,
            Target::Env(name) => read_kv(&read_text(&ctx.config.join(ENV_FILE))?, Format::Shell, name),
            Target::FontConfig(name) => read_font(&read_text(&ctx.config.join(FONT_FILE))?, name),
            Target::GSettings { schema, key } => {
                Some(ctx.run("gsettings", &["get", schema, key])?.trim_matches('\'').to_owned())
            }
            Target::Sys { format: Format::Ini, path, group, key } => Ini::load(&ctx.system(path))?.get(group, key),
            Target::Sys { format, path, key, .. } => read_kv(&read_text(&ctx.system(path))?, *format, key),
            Target::Unit { name, user } => {
                let mut args = vec!["is-enabled", name];
                if *user {
                    args.insert(0, "--user");
                }
                // Exits with an error when disabled, so look at the word instead.
                let out = std::process::Command::new("systemctl").args(&args).output()?;
                match String::from_utf8_lossy(&out.stdout).trim() {
                    "enabled" | "enabled-runtime" | "static" | "indirect" | "alias" => Some("true".into()),
                    "disabled" | "masked" | "masked-runtime" => Some("false".into()),
                    _ => bail!("{name} isn't installed"),
                }
            }
            Target::Program(name) => program::read(ctx, name)?,
            Target::Action(_) => None,
        })
    }

    /// What is really in effect: the user's value, or one set by the theme or distro.
    pub fn read_effective(&self, ctx: &Context, scope: Option<&str>) -> Result<Option<String>> {
        let own = self.read(ctx, scope)?;
        if own.is_some() {
            return Ok(own);
        }
        match self {
            Target::KConfig { file, group, key } => {
                for dir in [ctx.config.join("kdedefaults"), ctx.system("/etc/xdg")] {
                    let found = Ini::load(&dir.join(file))?.get(&in_scope(group, scope), key);
                    if found.is_some() {
                        return Ok(found);
                    }
                }
                Ok(None)
            }
            Target::Sys { format: Format::Sysctl, key, .. } => {
                let path = ctx.system(&format!("/proc/sys/{}", key.replace('.', "/")));
                Ok(std::fs::read_to_string(path).ok().map(|t| t.trim().to_owned()))
            }
            _ => Ok(None),
        }
    }

    /// Has an administrator locked this setting?
    pub fn is_locked(&self, ctx: &Context, scope: Option<&str>) -> bool {
        let Target::KConfig { file, group, key } = self else { return false };
        [ctx.config.join(file), ctx.system("/etc/xdg").join(file)]
            .iter()
            .any(|p| Ini::load(p).is_ok_and(|i| i.is_locked(&in_scope(group, scope), key)))
    }

    /// Stores `value`, or goes back to unset when it's `None`. Storage that can't be
    /// unset gets `fallback`, the documented default.
    pub fn write(&self, ctx: &Context, scope: Option<&str>, value: Option<&str>, fallback: &str) -> Result<()> {
        let or_fallback = value.unwrap_or(fallback);
        match self {
            Target::KConfig { file, group, key } => {
                let group = in_scope(group, scope);
                edit_ini(&ctx.config.join(file), &group, key, value, false)?;
                if ctx.live {
                    // Not fatal: the file is right, apps just notice later.
                    let _ = live::config_changed(file, &group, key);
                }
            }
            Target::Konsole { group, key } => write_konsole(ctx, group, key, value)?,
            Target::Applet { plugins, group, key } => write_each(ctx, &applets(plugins, group), &write_js(key), value, fallback)?,
            Target::Desktop { group, key } if group == PROPERTY => write_each(ctx, DESKTOPS, &format!("w[{}]=v;", js(key)), value, fallback)?,
            Target::Desktop { group, key } => {
                write_each(ctx, DESKTOPS, &format!("w.currentConfigGroup=[{}]; {}", js(group), write_js(key)), value, fallback)?;
            }
            Target::Wallpaper { plugin, group, key } => {
                let body = format!("w.currentConfigGroup=['Wallpaper',{},{}]; {}", js(plugin), js(group), write_js(key));
                write_each(ctx, DESKTOPS, &body, value, fallback)?;
            }
            Target::Panel(prop) => {
                let literal = match or_fallback {
                    v if v == "true" || v == "false" || v.parse::<i64>().is_ok() => v.to_owned(),
                    v => js(v),
                };
                session_run(ctx, &format!(
                    "var p=panels()[{}]; if(p){{ p[{}]={literal}; print(1); }} else {{ print(0); }}", panel_index(scope)?, js(prop)))?;
            }
            Target::Shortcut { component, action } => set_shortcut(component, action, or_fallback)?,
            Target::Shell(id) => shell::write(ctx, id, value)?,
            Target::Env(name) => {
                edit_kv(&ctx.config.join(ENV_FILE), Format::Shell, name, value)?;
            }
            Target::FontConfig(name) => write_font(ctx, name, value)?,
            Target::GSettings { schema, key } => {
                match value {
                    Some(v) => ctx.run("gsettings", &["set", schema, key, v])?,
                    None => ctx.run("gsettings", &["reset", schema, key])?,
                };
            }
            Target::Sys { format: Format::Ini, path, group, key } => {
                edit_ini(&ctx.system(path), group, key, value, path.contains(OWN_FILE))?;
            }
            Target::Sys { format: Format::Sysctl, path, key, .. } => write_sysctl(ctx, &ctx.system(path), key, value)?,
            Target::Sys { format, path, key, .. } => edit_kv(&ctx.system(path), *format, key, value)?,
            Target::Unit { name, user } => {
                let mut args = vec![if or_fallback == "true" { "enable" } else { "disable" }, "--now", name];
                if *user {
                    args.insert(0, "--user");
                }
                ctx.run("systemctl", &args)?;
            }
            Target::Program(name) => program::write(ctx, name, value, fallback)?,
            Target::Action(_) => bail!("actions can't be stored"),
        }
        Ok(())
    }

    /// Desktop refreshes this change needs.
    pub fn hooks(&self, scope: Option<&str>) -> Vec<String> {
        match self {
            Target::KConfig { file, group, key } => live::hooks_for(file, &in_scope(group, scope), key),
            Target::Program(name) => program::hooks(name),
            Target::Sys { path, .. } => program::system_hooks(path),
            _ => vec![],
        }
    }
}

fn in_scope(group: &str, scope: Option<&str>) -> String {
    group.replace("{scope}", scope.unwrap_or("AC"))
}

/// Panels are addressed by position (0 = first) so profiles work on other computers.
fn panel_index(scope: Option<&str>) -> Result<usize> {
    scope.unwrap_or("0").parse().context("bad panel number")
}

fn read_text(path: &std::path::Path) -> Result<String> {
    match std::fs::read_to_string(path) {
        Ok(t) => Ok(t),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(String::new()),
        Err(e) => Err(e).with_context(|| format!("Couldn't read {}", path.display())),
    }
}

fn edit_ini(path: &std::path::Path, group: &str, key: &str, value: Option<&str>, own: bool) -> Result<()> {
    let mut ini = Ini::load(path)?;
    match value {
        Some(v) => ini.set(group, key, v),
        None => ini.unset(group, key),
    }
    if value.is_none() && !path.exists() {
        return Ok(());
    }
    if own && ini.is_empty() {
        return Ok(std::fs::remove_file(path)?);
    }
    ini.save(path)
}

fn read_kv(text: &str, format: Format, key: &str) -> Option<String> {
    let value = text.lines().rev().find_map(|l| {
        let (k, v) = l.split_once('=')?;
        (k.trim() == key).then(|| v.trim())
    })?;
    if format != Format::Shell {
        return Some(value.to_owned());
    }
    for quote in ['"', '\''] {
        if let Some(inner) = value.strip_prefix(quote).and_then(|v| v.strip_suffix(quote)) {
            return Some(inner.to_owned());
        }
    }
    Some(value.to_owned())
}

/// The kernel only forgets a setting when it restarts, so the value it had before Sulfur's first
/// change is kept as a comment next to ours, and handed back when ours goes.
fn write_sysctl(ctx: &Context, path: &std::path::Path, key: &str, value: Option<&str>) -> Result<()> {
    let running = ctx.system(&format!("/proc/sys/{}", key.replace('.', "/")));
    let note = format!("# before: {key}");
    let text = read_text(path)?;
    if value.is_some() {
        if read_kv(&text, Format::Sysctl, key).is_none() {
            if let Ok(before) = std::fs::read_to_string(&running) {
                edit_kv(path, Format::Sysctl, &note, Some(before.trim()))?;
            }
        }
        return edit_kv(path, Format::Sysctl, key, value);
    }
    edit_kv(path, Format::Sysctl, key, None)?;
    if let Some(before) = read_kv(&text, Format::Sysctl, &note) {
        edit_kv(path, Format::Sysctl, &note, None)?;
        if running.exists() {
            // Some settings can't be relaxed while running. Those change back at the next start.
            let _ = std::fs::write(&running, before);
        }
    }
    Ok(())
}

fn edit_kv(path: &std::path::Path, format: Format, key: &str, value: Option<&str>) -> Result<()> {
    let text = read_text(path)?;
    let mut lines: Vec<String> = text.lines().map(str::to_owned).collect();
    let is_key = |l: &String| l.split_once('=').is_some_and(|(k, _)| k.trim() == key);
    match value {
        Some(v) => {
            ensure!(!v.contains(['"', '\\', '$', '`', '\n']), "\"{v}\" has characters that aren't safe in {}", path.display());
            let line = match format {
                Format::Sysctl => format!("{key} = {v}"),
                _ if !v.is_empty() && v.chars().all(|c| c.is_ascii_alphanumeric() || "._-/".contains(c)) => format!("{key}={v}"),
                _ => format!("{key}=\"{v}\""),
            };
            match lines.iter().rposition(is_key) {
                Some(i) => lines[i] = line,
                None => lines.push(line),
            }
        }
        None => lines.retain(|l| !is_key(l)),
    }
    if lines.iter().all(|l| l.trim().is_empty()) && path.to_string_lossy().contains(OWN_FILE) {
        if path.exists() {
            std::fs::remove_file(path)?;
        }
        return Ok(());
    }
    write_atomic(path, &(lines.join("\n") + "\n"))
}

// ---- Font rendering ----

fn read_font(text: &str, name: &str) -> Option<String> {
    let line = text.lines().find(|l| l.contains(&format!("name=\"{name}\"")))?;
    let inner = line.split("assign\">").nth(1)?.split("</edit>").next()?;
    let value = inner.split('>').nth(1)?.split('<').next()?;
    Some(value.to_owned())
}

fn write_font(ctx: &Context, name: &str, value: Option<&str>) -> Result<()> {
    let path = ctx.config.join(FONT_FILE);
    let text = read_text(&path)?;
    let mut edits: Vec<String> = text.lines().filter(|l| l.contains("<edit ") && !l.contains(&format!("name=\"{name}\""))).map(str::to_owned).collect();
    if let Some(v) = value {
        ensure!(v.chars().all(|c| c.is_ascii_alphanumeric()), "\"{v}\" isn't valid here");
        let tag = if v == "true" || v == "false" { "bool" } else { "const" };
        edits.push(format!("  <match target=\"pattern\"><edit name=\"{name}\" mode=\"assign\"><{tag}>{v}</{tag}></edit></match>"));
    }
    if edits.is_empty() {
        if path.exists() {
            std::fs::remove_file(&path)?;
        }
        return Ok(());
    }
    write_atomic(&path, &format!(
        "<?xml version=\"1.0\"?>\n<!DOCTYPE fontconfig SYSTEM \"urn:fontconfig:fonts.dtd\">\n<!-- Written by Sulfur -->\n<fontconfig>\n{}\n</fontconfig>\n",
        edits.join("\n")))
}

// ---- Plasma's scripting interface ----

// One option can live in several places at once: a wallpaper per screen, a clock per panel.
// Reading gives one value if they all agree. If not, it gives a list, so undo can put each
// one back as it was.

const EACH: &str = "each:";
pub(crate) const DESKTOPS: &str = "desktops().forEach(visit);";

fn write_js(key: &str) -> String {
    format!("w.writeConfig({},v); w.reloadConfig();", js(key))
}

/// Calls `visit` for every widget of the given types, including the system tray's insides,
/// which were a hidden desktop of their own until Plasma 6.8.
fn applets(plugins: &[String], group: &str) -> String {
    format!(
        "var want={0}; function found(w){{ w.currentConfigGroup=[{1}]; visit(w); }} \
         panels().concat(desktops()).forEach(function(box){{ box.widgets().forEach(function(w){{ \
           if(want.indexOf(w.type)>=0) found(w); \
           if(w.type==='org.kde.plasma.systemtray' && want.indexOf('org.kde.plasma.private.systemtray')>=0){{ \
             w.currentConfigGroup=[]; var id=w.readConfig('SystrayContainmentId'); \
             found(id && desktopById(id) || w); }} \
         }}); }});",
        serde_json::to_string(plugins).expect("strings always serialise"),
        js(group)
    )
}

/// `places` calls `visit(w)`; `value` is an expression using `w`.
pub(crate) fn read_each(ctx: &Context, places: &str, value: &str) -> Result<Option<String>> {
    ensure!(ctx.live, "Plasma isn't running");
    let script = format!(
        "var UNSET={}; var out=[]; function visit(w){{ var v=String({value}); out.push(v===UNSET ? null : v); }} {places} print(JSON.stringify(out));",
        js(UNSET)
    );
    let text = live::eval(&script)?;
    let values: Vec<Option<String>> = serde_json::from_str(&text).with_context(|| format!("Plasma reported: {text}"))?;
    let first = values.first().context(MISSING)?;
    Ok(if values.iter().all(|v| v == first) { first.clone() } else { Some(format!("{EACH}{text}")) })
}

/// `body` stores `v` in `w`.
pub(crate) fn write_each(ctx: &Context, places: &str, body: &str, value: Option<&str>, fallback: &str) -> Result<()> {
    ensure!(ctx.live, "Plasma isn't running");
    let values: Vec<Option<String>> = match value.and_then(|v| v.strip_prefix(EACH)) {
        Some(list) => serde_json::from_str(list)?,
        None => vec![value.map(str::to_owned)],
    };
    let values: Vec<String> = values.into_iter().map(|v| v.unwrap_or_else(|| fallback.to_owned())).collect();
    let script = format!(
        "var all={}; var n=0; function visit(w){{ var v=all[Math.min(n,all.length-1)]; {body} n++; }} {places} print(n);",
        serde_json::to_string(&values)?
    );
    match live::eval(&script)?.as_str() {
        "0" => bail!(MISSING),
        n if n.parse::<u32>().is_ok() => Ok(()),
        error => bail!("Plasma reported: {error}"),
    }
}

/// Something to show for a setting: the first one, if there are several.
pub fn first_value(raw: String) -> Option<String> {
    match raw.strip_prefix(EACH) {
        Some(list) => serde_json::from_str::<Vec<Option<String>>>(list).ok()?.into_iter().next()?,
        None => Some(raw),
    }
}

const MISSING: &str = "You don't have this on your desktop or panels";

fn session_value(ctx: &Context, script: &str) -> Result<Option<String>> {
    ensure!(ctx.live, "Plasma isn't running");
    match live::eval(script)?.as_str() {
        "" | "null" | "undefined" => bail!(MISSING),
        UNSET => Ok(None),
        value => Ok(Some(value.to_owned())),
    }
}

fn session_run(ctx: &Context, script: &str) -> Result<()> {
    ensure!(ctx.live, "Plasma isn't running");
    match live::eval(script)?.as_str() {
        "" | "null" | "0" => bail!(MISSING),
        other if other.parse::<u32>().is_ok() => Ok(()),
        error => bail!("Plasma reported: {error}"),
    }
}

fn set_shortcut(component: &str, action: &str, text: &str) -> Result<()> {
    let keys = shortcut::parse_list(text)?;
    for key in &keys {
        if let Some((c, a, name)) = live::shortcut_owner(*key)? {
            if (c.as_str(), a.as_str()) != (component, action) {
                bail!("{} is already used for \"{}\"", shortcut::format(*key), if name.is_empty() { a } else { name });
            }
        }
    }
    live::set_shortcut(component, action, &keys)
}

// ---- Konsole ----

const KONSOLE_OWN: &str = "Sulfur.profile";

/// The default profile's path, and whether the user has chosen one.
fn konsole_profile(ctx: &Context) -> Result<(PathBuf, bool)> {
    let name = Ini::load(&ctx.config.join("konsolerc"))?.get("Desktop Entry", "DefaultProfile");
    let chosen = name.as_deref().filter(|n| !n.is_empty() && !n.contains('/'));
    Ok((ctx.data.join("konsole").join(chosen.unwrap_or(KONSOLE_OWN)), chosen.is_some()))
}

fn write_konsole(ctx: &Context, group: &str, key: &str, value: Option<&str>) -> Result<()> {
    let (path, chosen) = konsole_profile(ctx)?;
    if value.is_none() && !path.exists() {
        return Ok(());
    }
    let mut ini = Ini::load(&path)?;
    match value {
        Some(v) => ini.set(group, key, v),
        None => ini.unset(group, key),
    }
    let konsolerc = ctx.config.join("konsolerc");
    if path.ends_with(KONSOLE_OWN) {
        // Built-in profiles can't be edited, so changes go in a profile of our own.
        let mut bare = ini.clone();
        bare.unset("General", "Name");
        bare.unset("General", "Parent");
        if bare.is_empty() {
            std::fs::remove_file(&path)?;
            return edit_ini(&konsolerc, "Desktop Entry", "DefaultProfile", None, false);
        }
        ini.set("General", "Name", "Sulfur");
        ini.set("General", "Parent", "FALLBACK/");
    }
    write_atomic(&path, &ini.text())?;
    if !chosen {
        edit_ini(&konsolerc, "Desktop Entry", "DefaultProfile", Some(KONSOLE_OWN), false)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    #[test]
    fn several_values_show_the_first() {
        use super::first_value;
        assert_eq!(first_value("a".into()).as_deref(), Some("a"));
        assert_eq!(first_value("each:[\"b\",\"c\"]".into()).as_deref(), Some("b"));
        assert_eq!(first_value("each:[null,\"c\"]".into()), None);
    }

    use super::*;

    #[test]
    fn shell_files_keep_other_lines() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("grub");
        let original = "# comment\nGRUB_TIMEOUT=5\nGRUB_CMDLINE_LINUX=\"\"\n";
        std::fs::write(&path, original).unwrap();
        edit_kv(&path, Format::Shell, "GRUB_TIMEOUT", Some("2")).unwrap();
        edit_kv(&path, Format::Shell, "GRUB_CMDLINE_LINUX_DEFAULT", Some("quiet splash")).unwrap();
        let text = std::fs::read_to_string(&path).unwrap();
        assert_eq!(text, "# comment\nGRUB_TIMEOUT=2\nGRUB_CMDLINE_LINUX=\"\"\nGRUB_CMDLINE_LINUX_DEFAULT=\"quiet splash\"\n");
        assert_eq!(read_kv(&text, Format::Shell, "GRUB_CMDLINE_LINUX_DEFAULT").unwrap(), "quiet splash");
        edit_kv(&path, Format::Shell, "GRUB_TIMEOUT", Some("5")).unwrap();
        edit_kv(&path, Format::Shell, "GRUB_CMDLINE_LINUX_DEFAULT", None).unwrap();
        assert_eq!(std::fs::read_to_string(&path).unwrap(), original);
    }

    #[test]
    fn shell_files_refuse_code() {
        let dir = tempfile::tempdir().unwrap();
        for bad in ["$(reboot)", "`id`", "a\" ; rm"] {
            assert!(edit_kv(&dir.path().join("grub"), Format::Shell, "X", Some(bad)).is_err());
        }
    }

    #[test]
    fn konsole_profile_is_created_and_cleaned_up() {
        let dir = tempfile::tempdir().unwrap();
        let ctx = Context::sandbox(dir.path());
        let t = Target::parse("konsole:Appearance#ColorScheme").unwrap();
        t.write(&ctx, None, Some("Breeze"), "").unwrap();
        assert_eq!(t.read(&ctx, None).unwrap().as_deref(), Some("Breeze"));
        t.write(&ctx, None, None, "").unwrap();
        assert!(!ctx.data.join("konsole/Sulfur.profile").exists());
        assert_eq!(konsole_profile(&ctx).unwrap().1, false);
    }
}
