//! Settings that have their own program for changing them.

use anyhow::{bail, ensure, Context as _, Result};
use std::fs;

use crate::context::Context;
use crate::ini::{write_atomic, Ini};

struct Setter {
    name: &'static str,
    root: bool,
    label: &'static str,
    hooks: &'static [&'static str],
}

const fn setter(name: &'static str, root: bool, label: &'static str, hooks: &'static [&'static str]) -> Setter {
    Setter { name, root, label, hooks }
}

const SETTERS: &[Setter] = &[
    setter("global-theme", false, "Global theme", &["kwin", "icons"]),
    setter("color-scheme", false, "Colour scheme", &["palette", "kwin"]),
    setter("accent-color", false, "Accent colour", &["palette", "kwin"]),
    setter("xkb-caps", false, "Caps Lock key", &["keyboard"]),
    setter("xkb-compose", false, "Compose key", &["keyboard"]),
    setter("xkb-switch", false, "Layout switch keys", &["keyboard"]),
    setter("default-browser", false, "Default web browser", &[]),
    setter("window-decoration", false, "Window decoration", &["kwin"]),
    setter("open-close-effect", false, "Window open and close effect", &["kwin"]),
    setter("minimize-effect", false, "Minimise effect", &["kwin"]),
    setter("desktop-switch-effect", false, "Desktop switching effect", &["kwin"]),
    setter("cursor-theme", false, "Cursor theme", &[]),
    setter("cursor-size", false, "Cursor size", &[]),
    setter("plasma-style", false, "Plasma style", &[]),
    setter("wallpaper-image", false, "Wallpaper picture", &[]),
    setter("power-profile", false, "Active power profile", &[]),
    setter("hostname", true, "/etc/hostname", &[]),
    setter("ntp", true, "Network time", &[]),
    setter("plymouth-theme", true, "Boot splash theme", &[]),
    setter("charge-limit", true, "Battery charge limit", &[]),
    setter("systemd-boot-timeout", true, "systemd-boot menu time", &[]),
];

/// Files a user-level setter may touch, so undo can put back everything it changed.
pub const SIDE_EFFECT_FILES: &[&str] =
    &["kdeglobals", "kwinrc", "plasmarc", "kcminputrc", "ksplashrc", "breezerc", "kscreenlockerrc", "klaunchrc", "kxkbrc", "mimeapps.list"];

const BOOT_TIMEOUT: &str = "/sys/firmware/efi/efivars/LoaderConfigTimeout-4a67b082-0a4c-41cf-b6c7-440b29bb8c4f";
const CHARGE_RULE: &str = "/etc/tmpfiles.d/sulfur-battery.conf";

fn find(name: &str) -> Option<&'static Setter> {
    SETTERS.iter().find(|s| s.name == name)
}
pub fn exists(name: &str) -> bool {
    find(name).is_some()
}
pub fn needs_root(name: &str) -> bool {
    find(name).is_some_and(|s| s.root)
}
pub fn describe(name: &str) -> &'static str {
    find(name).map_or("", |s| s.label)
}
pub fn hooks(name: &str) -> Vec<String> {
    let own = find(name).map(|s| s.hooks).unwrap_or_default().iter().map(|h| h.to_string());
    own.chain(effect_group(name).unwrap_or_default().iter().map(|e| format!("load:{e}"))).collect()
}

fn config(ctx: &Context, file: &str, group: &str, key: &str) -> Result<Option<String>> {
    Ok(Ini::load(&ctx.config.join(file))?.get(group, key))
}

/// Effects of which only one should be on, with the one Plasma uses by default first.
fn effect_group(name: &str) -> Option<&'static [&'static str]> {
    Some(match name {
        "open-close-effect" => &["scale", "fade", "glide"],
        "minimize-effect" => &["squash", "magiclamp"],
        "desktop-switch-effect" => &["slide", "fadedesktop"],
        _ => return None,
    })
}

/// Keyboard options share one list, told apart by how they start.
fn xkb_group(name: &str) -> Option<&'static [&'static str]> {
    Some(match name {
        "xkb-caps" => &["caps:", "ctrl:nocaps", "ctrl:swapcaps"],
        "xkb-compose" => &["compose:"],
        "xkb-switch" => &["grp:"],
        _ => return None,
    })
}

fn xkb_options(ini: &Ini) -> Vec<String> {
    ini.get("Layout", "Options").unwrap_or_default().split(',').filter(|o| !o.is_empty()).map(str::to_owned).collect()
}

const BROWSER_TYPES: [&str; 3] = ["x-scheme-handler/https", "x-scheme-handler/http", "text/html"];

pub fn read(ctx: &Context, name: &str) -> Result<Option<String>> {
    if let Some(prefixes) = xkb_group(name) {
        let ini = Ini::load(&ctx.config.join("kxkbrc"))?;
        return Ok(xkb_options(&ini).into_iter().find(|o| prefixes.iter().any(|p| o.starts_with(p))));
    }
    if let Some(effects) = effect_group(name) {
        let ini = Ini::load(&ctx.config.join("kwinrc"))?;
        let states: Vec<_> = effects.iter().map(|e| ini.get("Plugins", &format!("{e}Enabled"))).collect();
        if states.iter().all(Option::is_none) {
            return Ok(None);
        }
        let on = states.iter().enumerate().rposition(|(i, s)| s.as_deref().map_or(i == 0, |v| v == "true"));
        return Ok(Some(on.map_or("none", |i| effects[i]).to_owned()));
    }
    match name {
        "default-browser" => {
            let ini = Ini::load(&ctx.config.join("mimeapps.list"))?;
            Ok(ini.get("Default Applications", BROWSER_TYPES[0]).map(|v| v.trim_end_matches(';').to_owned()))
        }
        "window-decoration" => {
            let ini = Ini::load(&ctx.config.join("kwinrc"))?;
            let (library, theme) = (ini.get("org.kde.kdecoration2", "library"), ini.get("org.kde.kdecoration2", "theme"));
            Ok(library.map(|l| format!("{l}|{}", theme.unwrap_or_default())))
        }
        "global-theme" => config(ctx, "kdeglobals", "KDE", "LookAndFeelPackage"),
        "color-scheme" => config(ctx, "kdeglobals", "General", "ColorScheme"),
        "accent-color" => {
            let raw = config(ctx, "kdeglobals", "General", "AccentColor")?;
            Ok(raw.and_then(|r| {
                let p: Vec<u8> = r.split(',').filter_map(|x| x.trim().parse().ok()).collect();
                (p.len() >= 3).then(|| format!("#{:02x}{:02x}{:02x}", p[0], p[1], p[2]))
            }))
        }
        "cursor-theme" => config(ctx, "kcminputrc", "Mouse", "cursorTheme"),
        "cursor-size" => config(ctx, "kcminputrc", "Mouse", "cursorSize"),
        "plasma-style" => config(ctx, "plasmarc", "Theme", "name"),
        "wallpaper-image" => {
            // Other wallpaper types come back as "plugin:<name>", so undo can switch back to them.
            let value = "(w.wallpaperPlugin!=='org.kde.image' ? 'plugin:'+w.wallpaperPlugin : \
                (w.currentConfigGroup=['Wallpaper','org.kde.image','General'], String(w.readConfig('Image',UNSET)).replace('file://','')))";
            crate::target::read_each(ctx, crate::target::DESKTOPS, value)
        }
        "power-profile" => ctx.run("powerprofilesctl", &["get"]).map(Some),
        "hostname" => Ok(fs::read_to_string(ctx.system("/etc/hostname")).ok().map(|t| t.trim().to_owned())),
        "ntp" => Ok(Some((ctx.run("timedatectl", &["show", "-p", "NTP", "--value"])? == "yes").to_string())),
        "plymouth-theme" => read_plymouth(ctx),
        "charge-limit" => {
            let text = fs::read_to_string(ctx.system(CHARGE_RULE)).unwrap_or_default();
            Ok(text.split_whitespace().last().map(str::to_owned))
        }
        "systemd-boot-timeout" => {
            // `bootctl set-timeout` stores this in the firmware: 4 bytes of flags, then UTF-16.
            Ok(fs::read(ctx.system(BOOT_TIMEOUT)).ok().map(|bytes| {
                let units: Vec<u16> = bytes.get(4..).unwrap_or_default().chunks_exact(2).map(|b| u16::from_le_bytes([b[0], b[1]])).collect();
                String::from_utf16_lossy(&units).trim_end_matches('\0').to_owned()
            }))
        }
        _ => bail!("unknown setting {name}"),
    }
}

const SPLASHES: &str = "/usr/share/plymouth/themes";
/// Every distro but Ubuntu has this. Ubuntu picks the theme with update-alternatives.
const SPLASH_TOOL: &str = "plymouth-set-default-theme";

fn read_plymouth(ctx: &Context) -> Result<Option<String>> {
    if let Some(tool) = ctx.find_program(SPLASH_TOOL) {
        return ctx.run(&tool.display().to_string(), &[]).map(Some);
    }
    let link = ctx.system(SPLASHES).join("default.plymouth");
    let theme = fs::canonicalize(link).context("Plymouth isn't installed")?;
    Ok(theme.file_stem().map(|s| s.to_string_lossy().into_owned()))
}

pub fn write(ctx: &Context, name: &str, value: Option<&str>, fallback: &str) -> Result<()> {
    let v = value.unwrap_or(fallback);
    ensure!(!v.starts_with('-'), "\"{v}\" isn't valid here");
    if let Some(prefixes) = xkb_group(name) {
        let path = ctx.config.join("kxkbrc");
        let mut ini = Ini::load(&path)?;
        let mut options = xkb_options(&ini);
        options.retain(|o| !prefixes.iter().any(|p| o.starts_with(p)));
        options.extend(value.filter(|v| *v != "default").map(str::to_owned));
        if options.is_empty() {
            ini.unset("Layout", "Options");
            ini.unset("Layout", "ResetOldOptions");
        } else {
            ini.set("Layout", "Options", &options.join(","));
            // Without this, options that were removed stay active.
            ini.set("Layout", "ResetOldOptions", "true");
        }
        return ini.save(&path);
    }
    if let Some(effects) = effect_group(name) {
        let path = ctx.config.join("kwinrc");
        let mut ini = Ini::load(&path)?;
        for effect in effects {
            let key = format!("{effect}Enabled");
            match value {
                Some(v) => ini.set("Plugins", &key, if v == *effect { "true" } else { "false" }),
                None => ini.unset("Plugins", &key),
            }
        }
        return ini.save(&path);
    }
    match name {
        "default-browser" => {
            let path = ctx.config.join("mimeapps.list");
            let mut ini = Ini::load(&path)?;
            for kind in BROWSER_TYPES {
                match value {
                    Some(v) => ini.set("Default Applications", kind, v),
                    None => ini.unset("Default Applications", kind),
                }
            }
            return ini.save(&path);
        }
        "window-decoration" => {
            let path = ctx.config.join("kwinrc");
            let mut ini = Ini::load(&path)?;
            match value.and_then(|v| v.split_once('|')) {
                Some((library, theme)) => {
                    ini.set("org.kde.kdecoration2", "library", library);
                    ini.set("org.kde.kdecoration2", "theme", theme);
                }
                None => ["library", "theme"].iter().for_each(|k| ini.unset("org.kde.kdecoration2", k)),
            }
            return ini.save(&path);
        }
        "global-theme" => ctx.run("plasma-apply-lookandfeel", &["--apply", v])?,
        "color-scheme" => ctx.run("plasma-apply-colorscheme", &[v])?,
        "accent-color" => return write_accent(ctx, value),
        // A new theme would otherwise bring its own default size.
        "cursor-theme" => match read(ctx, "cursor-size")? {
            Some(size) => ctx.run("plasma-apply-cursortheme", &["--size", &size, v])?,
            None => ctx.run("plasma-apply-cursortheme", &[v])?,
        },
        "cursor-size" => {
            let theme = read(ctx, "cursor-theme")?.unwrap_or_else(|| "breeze_cursors".into());
            // The program does nothing if the theme is already in use, size or no size.
            let path = ctx.config.join("kcminputrc");
            let mut ini = Ini::load(&path)?;
            ini.set("Mouse", "cursorTheme", "changing-size");
            ini.set("Mouse", "cursorSize", v);
            ini.save(&path)?;
            let said = ctx.run("plasma-apply-cursortheme", &["--size", v, &theme])?;
            ensure!(read(ctx, "cursor-size")?.as_deref() == Some(v), "This theme doesn't come in that size: {said}");
            String::new()
        }
        "plasma-style" => ctx.run("plasma-apply-desktoptheme", &[v])?,
        "wallpaper-image" => {
            ensure!(value != Some(""), "Choose a picture first");
            let body = "if(v.indexOf('plugin:')===0){ w.wallpaperPlugin=v.slice(7); } else { w.wallpaperPlugin='org.kde.image'; \
                w.currentConfigGroup=['Wallpaper','org.kde.image','General']; w.writeConfig('Image', v==='' ? '' : 'file://'+v); w.reloadConfig(); }";
            return crate::target::write_each(ctx, crate::target::DESKTOPS, body, value, "");
        }
        "power-profile" => ctx.run("powerprofilesctl", &["set", v])?,
        "hostname" => {
            ensure!(!v.is_empty(), "The computer needs a name");
            if ctx.find_program("hostnamectl").is_some() && ctx.run("hostnamectl", &["set-hostname", v]).is_ok() {
                return Ok(());
            }
            write_atomic(&ctx.system("/etc/hostname"), &format!("{v}\n"))?;
            String::new()
        }
        "ntp" => ctx.run("timedatectl", &["set-ntp", v])?,
        "plymouth-theme" => {
            let file = format!("{SPLASHES}/{v}/{v}.plymouth");
            ensure!(!v.contains('/') && ctx.system(&file).exists(), "There's no boot splash called \"{v}\"");
            match ctx.find_program(SPLASH_TOOL) {
                Some(tool) => ctx.run(&tool.display().to_string(), &["-R", v])?,
                None => {
                    let link = format!("{SPLASHES}/default.plymouth");
                    ctx.run("update-alternatives", &["--install", &link, "default.plymouth", &file, "10"])?;
                    ctx.run("update-alternatives", &["--set", "default.plymouth", &file])?;
                    ctx.run("update-initramfs", &["-u"])?
                }
            }
        }
        "charge-limit" => return write_charge_limit(ctx, value),
        // Empty clears it, so the time in loader.conf counts again.
        "systemd-boot-timeout" => ctx.run("bootctl", &["set-timeout", value.unwrap_or("")])?,
        _ => bail!("unknown setting {name}"),
    };
    Ok(())
}

fn write_accent(ctx: &Context, value: Option<&str>) -> Result<()> {
    if let Some(color) = value {
        // The program recolours everything but doesn't remember the accent, so do that here.
        let [r, g, b] = [1, 3, 5].map(|i| color.get(i..i + 2).and_then(|h| u8::from_str_radix(h, 16).ok()).unwrap_or(0));
        let path = ctx.config.join("kdeglobals");
        let mut ini = Ini::load(&path)?;
        ini.set("General", "AccentColor", &format!("{r},{g},{b}"));
        ini.save(&path)?;
        ctx.run("plasma-apply-colorscheme", &["--accent-color", color])?;
        return Ok(());
    }
    // There's no "no accent" switch, so forget the colour and load the scheme afresh.
    // Plasma skips a scheme that's already active, hence the detour through another one.
    let path = ctx.config.join("kdeglobals");
    let mut ini = Ini::load(&path)?;
    let scheme = ini.get("General", "ColorScheme").unwrap_or_else(|| "BreezeLight".into());
    ini.unset("General", "AccentColor");
    ini.unset("General", "LastUsedCustomAccentColor");
    ini.save(&path)?;
    ctx.run("plasma-apply-colorscheme", &[if scheme == "BreezeDark" { "BreezeLight" } else { "BreezeDark" }])?;
    ctx.run("plasma-apply-colorscheme", &[&scheme])?;
    Ok(())
}

/// Batteries whose charging the kernel can stop early.
fn limit_files(ctx: &Context) -> Vec<String> {
    let Ok(entries) = fs::read_dir(ctx.system("/sys/class/power_supply")) else { return vec![] };
    entries
        .flatten()
        .filter(|e| e.path().join("charge_control_end_threshold").exists())
        .map(|e| format!("/sys/class/power_supply/{}/charge_control_end_threshold", e.file_name().to_string_lossy()))
        .collect()
}

fn write_charge_limit(ctx: &Context, value: Option<&str>) -> Result<()> {
    let files = limit_files(ctx);
    let rule = ctx.system(CHARGE_RULE);
    if value.is_none() && rule.exists() {
        fs::remove_file(&rule)?;
    }
    if files.is_empty() {
        ensure!(value.is_none(), "This battery doesn't let Linux limit charging");
        return Ok(());
    }
    let limit = value.unwrap_or("100");
    for file in &files {
        fs::write(ctx.system(file), limit).with_context(|| format!("The battery refused {limit}%"))?;
    }
    if value.is_some() {
        let lines: String = files.iter().map(|f| format!("w {f} - - - - {limit}\n")).collect();
        write_atomic(&rule, &lines)?;
    }
    Ok(())
}

/// What has to be rebuilt or reloaded after editing a system file.
pub fn system_hooks(path: &str) -> Vec<String> {
    let hook = match path {
        "/etc/default/grub" => "grub",
        p if p.starts_with("/etc/sysctl.d/") => "sysctl",
        p if p.contains("/journald.conf.d/") => "journald",
        p if p.contains("/logind.conf.d/") => "logind",
        p if p.contains("/resolved.conf.d/") => "resolved",
        p if p.contains("/NetworkManager/") => "networkmanager",
        p if p.contains("/systemd/") => "daemon-reload",
        _ => return vec![],
    };
    vec![hook.to_owned()]
}

/// Runs in the admin helper.
pub fn run_system_hook(ctx: &Context, hook: &str) -> Result<()> {
    match hook {
        "grub" => {
            if ctx.find_program("update-grub").is_some() {
                return ctx.run("update-grub", &[]).map(drop);
            }
            let (tool, out) = if ctx.find_program("grub2-mkconfig").is_some() {
                ("grub2-mkconfig", "/boot/grub2/grub.cfg")
            } else {
                ("grub-mkconfig", "/boot/grub/grub.cfg")
            };
            // Build next to the real file and only swap it in if GRUB accepts it.
            let temp = format!("{out}.sulfur");
            ctx.run(tool, &["-o", &temp])?;
            let check = if tool == "grub2-mkconfig" { "grub2-script-check" } else { "grub-script-check" };
            if let Err(e) = ctx.run(check, &[&temp]) {
                let _ = fs::remove_file(&temp);
                return Err(e);
            }
            Ok(fs::rename(&temp, out)?)
        }
        "sysctl" => {
            // Another file may hold a value this kernel refuses, so only ours has to work.
            let _ = ctx.run("sysctl", &["--system"]);
            let own = "/etc/sysctl.d/99-sulfur.conf";
            if ctx.system(own).exists() { ctx.run("sysctl", &["-p", own]).map(drop) } else { Ok(()) }
        }
        "journald" => {
            // systemd refuses a service that restarts too often, which a few quick changes would hit.
            let _ = ctx.run("systemctl", &["reset-failed", "systemd-journald.service", "systemd-journald.socket", "systemd-journald-dev-log.socket"]);
            ctx.run("systemctl", &["restart", "systemd-journald"]).map(drop)
        }
        // Restarting logind would end the session; reloading is safe.
        "logind" => ctx.run("systemctl", &["reload", "systemd-logind"]).map(drop),
        "resolved" => ctx.run("systemctl", &["try-restart", "systemd-resolved"]).map(drop),
        "networkmanager" => ctx.run("systemctl", &["reload", "NetworkManager"]).map(drop),
        "daemon-reload" => ctx.run("systemctl", &["daemon-reload"]).map(drop),
        other => bail!("unknown system hook {other}"),
    }
}
