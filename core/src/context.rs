//! Where things live, and what this computer can do.

use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::OnceLock;

use crate::catalog::{Opt, Tool};
use crate::target::Target;

pub struct Context {
    pub home: PathBuf,
    /// ~/.config
    pub config: PathBuf,
    /// ~/.local/share
    pub data: PathBuf,
    /// "/" except in tests.
    pub root: PathBuf,
    /// Is there a desktop session to talk to?
    pub live: bool,
    versions: OnceLock<[Option<String>; 3]>,
}

fn env_dir(name: &str, fallback: PathBuf) -> PathBuf {
    std::env::var_os(name).map(PathBuf::from).filter(|p| p.is_absolute()).unwrap_or(fallback)
}

impl Context {
    pub fn from_env() -> Self {
        let home = env_dir("HOME", PathBuf::from("/root"));
        Context {
            config: env_dir("XDG_CONFIG_HOME", home.join(".config")),
            data: env_dir("XDG_DATA_HOME", home.join(".local/share")),
            home,
            root: "/".into(),
            live: std::env::var_os("DBUS_SESSION_BUS_ADDRESS").is_some(),
            versions: OnceLock::new(),
        }
    }

    /// Everything under one folder with no session, for tests.
    pub fn sandbox(dir: &Path) -> Self {
        let home = dir.join("home");
        Context {
            config: home.join(".config"),
            data: home.join(".local/share"),
            home,
            root: dir.join("root"),
            live: false,
            versions: OnceLock::new(),
        }
    }

    /// Maps an absolute system path into the (test) root.
    pub fn system(&self, path: &str) -> PathBuf {
        self.root.join(path.trim_start_matches('/'))
    }

    pub fn state_dir(&self) -> PathBuf {
        self.data.join("sulfur")
    }

    /// Runs a program and returns its output, or what it complained about.
    pub fn run(&self, program: &str, args: &[&str]) -> anyhow::Result<String> {
        let out = Command::new(program).args(args).output().map_err(|e| anyhow::anyhow!("Couldn't run {program}: {e}"))?;
        let stdout = String::from_utf8_lossy(&out.stdout).trim().to_owned();
        if !out.status.success() {
            let stderr = String::from_utf8_lossy(&out.stderr).trim().to_owned();
            anyhow::bail!("{program} failed: {}", if stderr.is_empty() { &stdout } else { &stderr });
        }
        Ok(stdout)
    }

    /// Finds a program, including admin ones that aren't on a normal user's PATH.
    pub fn find_program(&self, name: &str) -> Option<PathBuf> {
        let path = std::env::var_os("PATH").unwrap_or_default();
        std::env::split_paths(&path)
            .chain(["/usr/bin", "/usr/sbin", "/sbin", "/bin"].map(PathBuf::from))
            .map(|d| d.join(name))
            .find(|p| p.is_file())
    }

    /// Versions of Plasma, Dolphin and Konsole.
    fn versions(&self) -> &[Option<String>; 3] {
        self.versions.get_or_init(|| {
            ["plasmashell", "dolphin", "konsole"].map(|name| {
                let text = self.run(name, &["--version"]).ok()?;
                text.split_whitespace().last().map(str::to_owned)
            })
        })
    }

    pub fn plasma_version(&self) -> Option<&str> {
        self.versions()[0].as_deref()
    }

    pub fn session_type(&self) -> String {
        std::env::var("XDG_SESSION_TYPE").unwrap_or_default()
    }

    /// Why a tool can't be used here, if it can't.
    pub fn tool_problem(&self, tool: &Tool) -> Option<String> {
        if let Some(session) = &tool.session {
            let current = self.session_type();
            if !current.is_empty() && &current != session {
                return Some(format!("Only works in {} sessions", if session == "x11" { "X11" } else { "Wayland" }));
            }
        }
        let missing: Vec<_> = tool.requires.iter().filter(|r| !self.has(r)).map(String::as_str).collect();
        // Each may list alternatives. Naming the first is clearer than naming them all.
        let first = missing.iter().filter_map(|m| m.split('|').next()).find(|m| !m.starts_with('/'));
        if first.is_none() && !missing.is_empty() {
            return Some(format!("This computer doesn't have {}", missing[0].split('|').next().unwrap_or_default()));
        }
        first.map(|name| format!("Needs {name}, which isn't installed"))
    }

    /// `name` is a program, or an absolute path (alternatives separated by `|`).
    fn has(&self, name: &str) -> bool {
        name.split('|').any(|n| if n.starts_with('/') { self.system(n).exists() } else { self.find_program(n).is_some() })
    }

    /// Why one option can't be used here, if it can't.
    pub fn option_problem(&self, opt: &Opt) -> Option<String> {
        let (app, version) = match Target::parse(&opt.target).ok()? {
            Target::KConfig { file, .. } if file == "dolphinrc" => ("Dolphin", &self.versions()[1]),
            Target::KConfig { file, .. } if file == "konsolerc" => ("Konsole", &self.versions()[2]),
            _ => ("Plasma", &self.versions()[0]),
        };
        let version = version.as_deref()?;
        if let Some(since) = opt.since.as_deref().filter(|s| older(version, s)) {
            return Some(format!("Needs {app} {since} or newer"));
        }
        if let Some(until) = opt.until.as_deref().filter(|u| older(u, version)) {
            return Some(format!("Removed after {app} {until}"));
        }
        None
    }
}

/// Compares the first two parts of a version. Pre-releases like 6.7.80 count as 6.8.
fn older(a: &str, b: &str) -> bool {
    let parts = |v: &str| -> (u32, u32) {
        let mut p = v.split('.').map(|x| x.parse().unwrap_or(0));
        let (major, minor, patch) = (p.next().unwrap_or(0), p.next().unwrap_or(0), p.next().unwrap_or(0));
        (major, if (80..100).contains(&patch) { minor + 1 } else { minor })
    };
    parts(a) < parts(b)
}

#[cfg(test)]
mod tests {
    use super::older;

    #[test]
    fn compares_versions() {
        assert!(older("6.3.5", "6.4"));
        assert!(!older("6.4.0", "6.4"));
        assert!(!older("6.10.0", "6.9"));
        assert!(!older("6.7.80", "6.8"));
        assert!(older("24.12.3", "25.04"));
    }
}
