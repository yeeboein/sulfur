//! One-off jobs behind buttons. These don't change settings, so there's nothing to undo;
//! anything that deletes files only ever touches caches that rebuild themselves.

use anyhow::{bail, Result};
use std::{fs, path::Path};

use crate::context::Context;

/// (name, needs admin rights)
const ACTIONS: &[(&str, bool)] = &[
    ("restart-plasma", false),
    ("restart-kwin-effects", false),
    ("clear-thumbnails", false),
    ("clear-plasma-cache", false),
    ("rebuild-menu", false),
    ("rebuild-fonts", false),
    ("clear-recent", false),
    ("clear-clipboard", false),
    ("lock-now", false),
    ("test-splash", false),
    ("vacuum-journal", true),
    ("trim-now", true),
];

pub fn exists(name: &str) -> bool {
    ACTIONS.iter().any(|(n, _)| *n == name)
}
pub fn needs_root(name: &str) -> bool {
    ACTIONS.iter().any(|(n, root)| *n == name && *root)
}

/// Does the job and says what happened.
pub fn run(ctx: &Context, name: &str) -> Result<String> {
    let cache = std::env::var_os("XDG_CACHE_HOME").map_or_else(|| ctx.home.join(".cache"), Into::into);
    Ok(match name {
        "restart-plasma" => {
            if ctx.run("systemctl", &["--user", "restart", "plasma-plasmashell.service"]).is_err() {
                // Not `ctx.run`: the new Plasma would keep our output pipe open for ever.
                let null = std::process::Stdio::null;
                std::process::Command::new("kstart").args(["--", "plasmashell", "--replace"]).stdin(null()).stdout(null()).stderr(null()).spawn()?;
            }
            "Panels and desktop restarted".into()
        }
        "restart-kwin-effects" => {
            crate::live::run_hook(ctx, "kwin")?;
            "Window manager reloaded its settings".into()
        }
        "clear-thumbnails" => format!("Freed {}", human(clear(&cache.join("thumbnails"))?)),
        "clear-plasma-cache" => {
            let mut freed = 0;
            for entry in fs::read_dir(&cache).into_iter().flatten().flatten() {
                let name = entry.file_name().to_string_lossy().into_owned();
                if name.starts_with("plasma_theme_") || name.starts_with("plasma-svgelements") || name == "icon-cache.kcache" {
                    freed += entry.metadata()?.len();
                    fs::remove_file(entry.path())?;
                }
            }
            format!("Freed {}. Restart Plasma to rebuild it", human(freed))
        }
        "rebuild-menu" => ctx.run("kbuildsycoca6", &["--noincremental"]).map(|_| "App menu rebuilt".into())?,
        "rebuild-fonts" => ctx.run("fc-cache", &["-f"]).map(|_| "Font list rebuilt".into())?,
        "clear-recent" => {
            for path in [ctx.data.join("recently-used.xbel"), ctx.data.join("user-places.xbel.tbcache")] {
                if path.exists() {
                    fs::remove_file(path)?;
                }
            }
            clear(&ctx.data.join("RecentDocuments"))?;
            "Recent files list cleared".into()
        }
        "clear-clipboard" => {
            crate::live::call("org.kde.klipper", "/klipper", "org.kde.klipper.klipper", "clearClipboardHistory")?;
            "Clipboard history cleared".into()
        }
        "lock-now" => ctx.run("loginctl", &["lock-session"]).map(|_| "Locked".into())?,
        "test-splash" => ctx.run("ksplashqml", &["--test"]).map(|_| "Shown".into())?,
        "vacuum-journal" => ctx.run("journalctl", &["--vacuum-time=2weeks"]).map(|_| "Logs older than two weeks removed".into())?,
        "trim-now" => {
            let out = ctx.run("fstrim", &["-av"])?;
            if out.is_empty() { "No drives support trimming".into() } else { out }
        }
        _ => bail!("unknown action {name}"),
    })
}

/// Empties a folder but keeps the folder itself. Never follows links out of it.
fn clear(dir: &Path) -> Result<u64> {
    let Ok(entries) = fs::read_dir(dir) else { return Ok(0) };
    let mut freed = 0;
    for entry in entries.flatten() {
        let meta = fs::symlink_metadata(entry.path())?;
        if meta.is_dir() {
            freed += clear(&entry.path())?;
            fs::remove_dir(entry.path())?;
        } else {
            freed += meta.len();
            fs::remove_file(entry.path())?;
        }
    }
    Ok(freed)
}

fn human(bytes: u64) -> String {
    match bytes {
        0..=1023 => format!("{bytes} bytes"),
        1024..=1_048_575 => format!("{} KB", bytes / 1024),
        _ => format!("{:.1} MB", bytes as f64 / 1_048_576.0),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clears_only_inside_the_folder() {
        let dir = tempfile::tempdir().unwrap();
        let cache = dir.path().join("thumbnails");
        fs::create_dir_all(cache.join("large")).unwrap();
        fs::write(cache.join("large/a.png"), "12345").unwrap();
        fs::write(dir.path().join("keep"), "x").unwrap();
        assert_eq!(clear(&cache).unwrap(), 5);
        assert!(cache.exists() && dir.path().join("keep").exists());
        assert_eq!(fs::read_dir(&cache).unwrap().count(), 0);
    }
}
