//! Finds what's installed: themes, icons, cursors, fonts and so on.

use std::{collections::BTreeMap, fs, path::PathBuf};

use crate::catalog::Choice;
use crate::context::Context;
use crate::ini::Ini;

fn data_dirs(ctx: &Context) -> Vec<PathBuf> {
    let system = std::env::var("XDG_DATA_DIRS").unwrap_or_default();
    let system = if system.is_empty() { "/usr/local/share:/usr/share".to_owned() } else { system };
    std::iter::once(ctx.data.clone()).chain(system.split(':').map(|d| ctx.system(d))).collect()
}

/// The sizes in a theme's arrow, from the index at the start of an Xcursor file.
fn cursor_sizes(theme: &std::path::Path) -> std::collections::BTreeSet<u32> {
    let bytes = ["default", "left_ptr"].iter().find_map(|n| std::fs::read(theme.join("cursors").join(n)).ok()).unwrap_or_default();
    let word = |i: usize| bytes.get(i * 4..i * 4 + 4).map(|b| u32::from_le_bytes([b[0], b[1], b[2], b[3]]));
    if !bytes.starts_with(b"Xcur") {
        return Default::default();
    }
    let count = word(3).unwrap_or(0).min(1000) as usize;
    const IMAGE: u32 = 0xfffd_0002;
    (0..count).filter(|i| word(4 + i * 3) == Some(IMAGE)).filter_map(|i| word(5 + i * 3)).collect()
}

/// Entries of `sub` in every data folder. The user's own come first and win.
fn entries(ctx: &Context, sub: &str) -> Vec<PathBuf> {
    let mut dirs = data_dirs(ctx);
    if sub == "icons" {
        dirs.insert(0, ctx.home.clone());
    }
    dirs.iter()
        .map(|d| if sub == "icons" && *d == ctx.home { d.join(".icons") } else { d.join(sub) })
        .filter_map(|d| fs::read_dir(d).ok())
        .flat_map(|r| r.flatten().map(|e| e.path()))
        .collect()
}

fn stem(path: &std::path::Path) -> String {
    path.file_name().unwrap_or_default().to_string_lossy().into_owned()
}

/// Reads `Name` from a package's metadata.
fn package_name(dir: &std::path::Path) -> Option<String> {
    if let Ok(text) = fs::read_to_string(dir.join("metadata.json")) {
        let v: serde_json::Value = serde_json::from_str(&text).ok()?;
        return v["KPlugin"]["Name"].as_str().map(str::to_owned);
    }
    Ini::load(&dir.join("metadata.desktop")).ok()?.get("Desktop Entry", "Name")
}

pub fn list(ctx: &Context, source: &str) -> Vec<Choice> {
    let mut found: BTreeMap<String, String> = BTreeMap::new();
    let mut add = |id: String, name: Option<String>| {
        let label = name.filter(|n| !n.is_empty()).unwrap_or_else(|| id.clone());
        found.entry(id).or_insert(label);
    };
    match source {
        "color-schemes" => {
            for p in entries(ctx, "color-schemes").iter().filter(|p| p.extension().is_some_and(|e| e == "colors")) {
                let name = Ini::load(p).ok().and_then(|i| i.get("General", "Name"));
                add(stem(p).trim_end_matches(".colors").to_owned(), name);
            }
        }
        "global-themes" | "splash" => {
            for p in entries(ctx, "plasma/look-and-feel") {
                if source == "global-themes" || p.join("contents/splash/Splash.qml").exists() {
                    add(stem(&p), package_name(&p));
                }
            }
        }
        "plasma-styles" => entries(ctx, "plasma/desktoptheme")
            .iter()
            .filter(|p| p.join("metadata.json").exists() || p.join("metadata.desktop").exists())
            .for_each(|p| add(stem(p), package_name(p))),
        "icons" | "cursors" => {
            for p in entries(ctx, "icons") {
                let Ok(ini) = Ini::load(&p.join("index.theme")) else { continue };
                let is_cursor = p.join("cursors").exists() || p.join("cursors_scalable").exists();
                let has_icons = ini.get("Icon Theme", "Directories").is_some();
                let hidden = ini.get("Icon Theme", "Hidden").as_deref() == Some("true");
                if (source == "cursors" && is_cursor && !hidden) || (source == "icons" && has_icons && !hidden && stem(&p) != "hicolor") {
                    add(stem(&p), ini.get("Icon Theme", "Name"));
                }
            }
        }
        "cursor-sizes" => {
            let theme = crate::program::read(ctx, "cursor-theme").ok().flatten().unwrap_or_else(|| "breeze_cursors".into());
            for size in entries(ctx, "icons").iter().filter(|p| stem(p) == theme).flat_map(|p| cursor_sizes(p)) {
                add(size.to_string(), Some(format!("{size} px")));
            }
        }
        "sound-themes" => {
            for p in entries(ctx, "sounds") {
                if let Some(name) = Ini::load(&p.join("index.theme")).ok().and_then(|i| i.get("Sound Theme", "Name")) {
                    add(stem(&p), Some(name));
                }
            }
        }
        "decorations" => {
            add("org.kde.breeze|Breeze".into(), Some("Breeze".into()));
            for dir in ["/usr/lib/qt6/plugins", "/usr/lib64/qt6/plugins", "/usr/lib/x86_64-linux-gnu/qt6/plugins", "/usr/lib/aarch64-linux-gnu/qt6/plugins"] {
                for p in fs::read_dir(ctx.system(dir).join("org.kde.kdecoration3")).into_iter().flatten().flatten().map(|e| e.path()) {
                    let id = stem(&p).trim_end_matches(".so").to_owned();
                    if !id.contains("breeze") && !id.contains("aurorae") {
                        let name = id.rsplit('.').next().unwrap_or(&id).trim_end_matches("decoration");
                        let label = name[..1].to_uppercase() + &name[1..];
                        add(format!("{id}|{label}"), Some(label));
                    }
                }
            }
            for p in entries(ctx, "aurorae/themes") {
                let name = stem(&p);
                let label = package_name(&p);
                add(format!("org.kde.kwin.aurorae|__aurorae__svg__{name}"), label.or(Some(name)));
            }
        }
        "tabbox" => {
            for (id, label) in [("thumbnail_grid", "Thumbnail grid"), ("sidebar", "Sidebar"), ("coverswitch", "Cover switch"),
                ("flipswitch", "Flip switch"), ("compact", "Compact list"), ("big_icons", "Large icons")]
            {
                if entries(ctx, "kwin/tabbox").iter().chain(&entries(ctx, "kwin-wayland/tabbox")).any(|p| stem(p) == id) || !ctx.live {
                    add(id.into(), Some(label.into()));
                }
            }
        }
        "konsole-schemes" => {
            for p in entries(ctx, "konsole").iter().filter(|p| p.extension().is_some_and(|e| e == "colorscheme")) {
                add(stem(p).trim_end_matches(".colorscheme").to_owned(), Ini::load(p).ok().and_then(|i| i.get("General", "Description")));
            }
            // These are built into Konsole, so there are no files to find.
            for (id, name) in [("BlackOnLightYellow", "Black on light yellow"), ("BlackOnWhite", "Black on white"), ("BlueOnBlack", "Blue on black"),
                ("Breeze", "Breeze"), ("Campbell", "Campbell"), ("DarkPastels", "Dark pastels"), ("GreenOnBlack", "Green on black"), ("Linux", "Linux"),
                ("RedOnBlack", "Red on black"), ("Solarized", "Solarized"), ("SolarizedLight", "Solarized light"), ("WhiteOnBlack", "White on black")]
            {
                add(id.into(), Some(name.into()));
            }
        }
        "sddm-themes" => {
            for p in fs::read_dir(ctx.system("/usr/share/sddm/themes")).into_iter().flatten().flatten().map(|e| e.path()) {
                add(stem(&p), Ini::load(&p.join("metadata.desktop")).ok().and_then(|i| i.get("SddmGreeterTheme", "Name")));
            }
        }
        "plymouth-themes" => {
            for p in fs::read_dir(ctx.system("/usr/share/plymouth/themes")).into_iter().flatten().flatten().map(|e| e.path()) {
                let file = p.join(format!("{}.plymouth", stem(&p)));
                if file.exists() {
                    add(stem(&p), Ini::load(&file).ok().and_then(|i| i.get("Plymouth Theme", "Name")));
                }
            }
        }
        "sessions" => {
            for dir in ["wayland-sessions", "xsessions"] {
                for p in fs::read_dir(ctx.system("/usr/share").join(dir)).into_iter().flatten().flatten().map(|e| e.path()) {
                    add(stem(&p).trim_end_matches(".desktop").to_owned(), Ini::load(&p).ok().and_then(|i| i.get("Desktop Entry", "Name")));
                }
            }
        }
        "browsers" | "mail" | "file-managers" | "text-editors" | "terminals" => {
            let want = match source {
                "browsers" => "x-scheme-handler/https",
                "mail" => "x-scheme-handler/mailto",
                "file-managers" => "inode/directory",
                "text-editors" => "text/plain",
                _ => "TerminalEmulator",
            };
            for p in entries(ctx, "applications").iter().filter(|p| p.extension().is_some_and(|e| e == "desktop")) {
                let Ok(ini) = Ini::load(p) else { continue };
                let field = |k: &str| ini.get("Desktop Entry", k).unwrap_or_default();
                let list = if source == "terminals" { field("Categories") } else { field("MimeType") };
                if list.split(';').any(|m| m == want) && field("NoDisplay") != "true" {
                    add(stem(p), Some(field("Name")));
                }
            }
        }
        "locales" => {
            for line in ctx.run("locale", &["-a"]).unwrap_or_default().lines().filter(|l| l.contains('_')) {
                add(line.replace(".utf8", ".UTF-8"), None);
            }
        }
        "fonts" | "mono-fonts" => {
            let filter = if source == "fonts" { ":" } else { ":spacing=100" };
            for line in ctx.run("fc-list", &[filter, "family"]).unwrap_or_default().lines() {
                if let Some(family) = line.split(',').next().filter(|f| !f.starts_with('.')) {
                    add(family.trim().to_owned(), None);
                }
            }
        }
        _ => {}
    }
    let mut out: Vec<Choice> = found.into_iter().map(|(value, label)| Choice { value, label }).collect();
    out.sort_by_key(|c| c.label.to_lowercase());
    out
}

/// Colours of a scheme for the preview: window, text, accent, view, button, titlebar.
pub fn scheme_colors(ctx: &Context, name: &str) -> Option<[String; 6]> {
    let file = data_dirs(ctx).into_iter().map(|d| d.join("color-schemes").join(format!("{name}.colors"))).find(|p| p.exists())?;
    let ini = Ini::load(&file).ok()?;
    let get = |g: &str, k: &str| {
        let raw = ini.get(g, k).unwrap_or_default();
        if raw.starts_with('#') {
            return raw;
        }
        let p: Vec<u8> = raw.split(',').filter_map(|x| x.trim().parse().ok()).collect();
        if p.len() < 3 { "#808080".into() } else { format!("#{:02x}{:02x}{:02x}", p[0], p[1], p[2]) }
    };
    Some([
        get("Colors:Window", "BackgroundNormal"),
        get("Colors:Window", "ForegroundNormal"),
        get("Colors:Selection", "BackgroundNormal"),
        get("Colors:View", "BackgroundNormal"),
        get("Colors:Button", "BackgroundNormal"),
        if ini.get("Colors:Header", "BackgroundNormal").is_some() { get("Colors:Header", "BackgroundNormal") } else { get("WM", "activeBackground") },
    ])
}
