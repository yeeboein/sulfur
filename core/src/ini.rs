//! Reads and edits KConfig-style INI files without disturbing anything else in them.
//!
//! Comments, ordering, unknown keys and line endings all survive an edit.

use anyhow::{bail, Context as _, Result};
use std::{fs, path::Path};

/// Separates nested group names, e.g. `[AC][Display]` is `AC/Display`.
pub const GROUP_SEP: char = '/';

#[derive(Default, Debug, Clone)]
pub struct Ini {
    lines: Vec<String>,
}

fn header(group: &str) -> String {
    group.split(GROUP_SEP).map(|g| format!("[{g}]")).collect()
}

/// `[A][B]` -> `A/B`. A trailing `[$i]` marks the group read-only.
fn parse_header(line: &str) -> Option<(String, bool)> {
    let inner = line.trim().strip_prefix('[')?.strip_suffix(']')?;
    let mut parts: Vec<&str> = inner.split("][").collect();
    let locked = parts.last() == Some(&"$i");
    if locked {
        parts.pop();
    }
    Some((parts.join("/"), locked))
}

/// Splits `Key[$e]=value` into (`Key`, `$e`, `value`). Translated keys are skipped.
fn parse_entry(line: &str) -> Option<(&str, &str, &str)> {
    let trimmed = line.trim_start();
    if trimmed.starts_with('#') || trimmed.starts_with('[') {
        return None;
    }
    let (key, value) = trimmed.split_once('=')?;
    let key = key.trim();
    let (name, flags) = match key.split_once('[') {
        Some((n, f)) => (n, f.trim_end_matches(']')),
        None => (key, ""),
    };
    if !flags.is_empty() && !flags.starts_with('$') {
        return None;
    }
    Some((name, flags, value.trim()))
}

pub fn escape(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    let last = value.chars().count().saturating_sub(1);
    for (i, c) in value.chars().enumerate() {
        match c {
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            // KConfig trims, so spaces at either end have to be escaped.
            ' ' if i == 0 || i == last => out.push_str("\\s"),
            c => out.push(c),
        }
    }
    out
}

pub fn unescape(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    let mut chars = value.chars();
    while let Some(c) = chars.next() {
        if c != '\\' {
            out.push(c);
            continue;
        }
        match chars.next() {
            Some('s') => out.push(' '),
            Some('n') => out.push('\n'),
            Some('r') => out.push('\r'),
            Some('t') => out.push('\t'),
            Some('\\') => out.push('\\'),
            Some(other) => {
                out.push('\\');
                out.push(other);
            }
            None => out.push('\\'),
        }
    }
    out
}

impl Ini {
    pub fn parse(text: &str) -> Self {
        Ini { lines: text.lines().map(str::to_owned).collect() }
    }

    /// A missing file reads as empty.
    pub fn load(path: &Path) -> Result<Self> {
        match fs::read_to_string(path) {
            Ok(text) => Ok(Self::parse(&text)),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Self::default()),
            Err(e) => Err(e).with_context(|| format!("Couldn't read {}", path.display())),
        }
    }

    pub fn text(&self) -> String {
        let mut text = self.lines.join("\n");
        if !text.is_empty() {
            text.push('\n');
        }
        text
    }

    /// Writes the file, or removes it if there's nothing left to say. An empty config
    /// means the same as none, but a link someone set up is kept.
    pub fn save(&self, path: &Path) -> Result<()> {
        if !self.text().is_empty() || path.is_symlink() {
            return write_atomic(path, &self.text());
        }
        if path.exists() {
            fs::remove_file(path)?;
        }
        Ok(())
    }

    pub fn is_empty(&self) -> bool {
        self.lines.iter().all(|l| l.trim().is_empty() || l.starts_with('#'))
    }

    /// Index of the last matching entry, as later entries win in KConfig.
    fn find(&self, group: &str, key: &str) -> Option<usize> {
        let mut current = String::new();
        let mut found = None;
        for (i, line) in self.lines.iter().enumerate() {
            if let Some((g, _)) = parse_header(line) {
                current = g;
            } else if current == group && parse_entry(line).is_some_and(|(k, _, _)| k == key) {
                found = Some(i);
            }
        }
        found
    }

    pub fn get(&self, group: &str, key: &str) -> Option<String> {
        let (_, flags, value) = parse_entry(&self.lines[self.find(group, key)?])?;
        (!flags.contains('d')).then(|| unescape(value))
    }

    /// Every (group, key, value) in the file.
    pub fn entries(&self) -> Vec<(String, String, String)> {
        let mut group = String::new();
        let mut out = vec![];
        for line in &self.lines {
            if let Some((g, _)) = parse_header(line) {
                group = g;
            } else if let Some((k, _, v)) = parse_entry(line) {
                out.push((group.clone(), k.to_owned(), unescape(v)));
            }
        }
        out
    }

    /// Has an administrator locked this setting with `[$i]`?
    pub fn is_locked(&self, group: &str, key: &str) -> bool {
        let file_locked = self.lines.iter().find(|l| !l.trim().is_empty()).is_some_and(|l| l.trim() == "[$i]");
        let group_locked = self.lines.iter().filter_map(|l| parse_header(l)).any(|(g, locked)| locked && g == group);
        let key_locked = self
            .find(group, key)
            .and_then(|i| parse_entry(&self.lines[i]).map(|(_, flags, _)| flags.contains('i')))
            .unwrap_or(false);
        file_locked || group_locked || key_locked
    }

    pub fn set(&mut self, group: &str, key: &str, value: &str) {
        let entry = format!("{key}={}", escape(value));
        if let Some(i) = self.find(group, key) {
            self.lines[i] = entry;
            return;
        }
        let start = self.lines.iter().position(|l| parse_header(l).is_some_and(|(g, _)| g == group));
        match start {
            Some(start) => {
                let mut at = start + 1;
                for (i, line) in self.lines.iter().enumerate().skip(start + 1) {
                    if parse_header(line).is_some() {
                        break;
                    }
                    if !line.trim().is_empty() {
                        at = i + 1;
                    }
                }
                self.lines.insert(at, entry);
            }
            None => {
                if self.lines.last().is_some_and(|l| !l.trim().is_empty()) {
                    self.lines.push(String::new());
                }
                self.lines.push(header(group));
                self.lines.push(entry);
            }
        }
    }

    pub fn unset(&mut self, group: &str, key: &str) {
        while let Some(i) = self.find(group, key) {
            self.lines.remove(i);
        }
        // Drop the heading too if nothing is left under it.
        let Some(start) = self.lines.iter().position(|l| parse_header(l).is_some_and(|(g, _)| g == group)) else {
            return;
        };
        let end = self.lines[start + 1..]
            .iter()
            .position(|l| parse_header(l).is_some())
            .map_or(self.lines.len(), |n| start + 1 + n);
        if self.lines[start + 1..end].iter().all(|l| l.trim().is_empty()) {
            self.lines.drain(start..end);
            while self.lines.last().is_some_and(|l| l.trim().is_empty()) {
                self.lines.pop();
            }
        }
    }
}

/// Writes through a temporary file, so a crash can't leave half a config behind.
/// Symlinks (common in dotfile setups) are followed rather than replaced.
pub fn write_atomic(path: &Path, text: &str) -> Result<()> {
    let real = fs::canonicalize(path).unwrap_or_else(|_| path.to_owned());
    let Some(dir) = real.parent() else { bail!("{} has no folder", real.display()) };
    fs::create_dir_all(dir).with_context(|| format!("Couldn't create {}", dir.display()))?;
    let name = real.file_name().unwrap_or_default().to_string_lossy();
    let temp = dir.join(format!(".{name}.sulfur-{}", std::process::id()));
    let result = (|| -> Result<()> {
        fs::write(&temp, text)?;
        if let Ok(meta) = fs::metadata(&real) {
            fs::set_permissions(&temp, meta.permissions())?;
        }
        fs::rename(&temp, &real)?;
        Ok(())
    })();
    if result.is_err() {
        let _ = fs::remove_file(&temp);
    }
    result.with_context(|| format!("Couldn't write {}", real.display()))
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = "# mine\n[General]\nName=x\nName[de]=y\n\n[AC][Display]\nDim[$e]=true\n";

    #[test]
    fn reads_nested_groups_and_flags() {
        let ini = Ini::parse(SAMPLE);
        assert_eq!(ini.get("General", "Name").as_deref(), Some("x"));
        assert_eq!(ini.get("AC/Display", "Dim").as_deref(), Some("true"));
        assert_eq!(ini.get("AC", "Dim"), None);
    }

    #[test]
    fn set_then_unset_restores_the_file() {
        for (group, key) in [("General", "New"), ("Other/Deep", "Key")] {
            let mut ini = Ini::parse(SAMPLE);
            ini.set(group, key, " spaced \\ value ");
            assert_eq!(ini.get(group, key).as_deref(), Some(" spaced \\ value "));
            ini.unset(group, key);
            assert_eq!(ini.text(), SAMPLE);
        }
    }

    #[test]
    fn respects_admin_locks() {
        assert!(Ini::parse("[$i]\n[A]\nB=1\n").is_locked("A", "B"));
        assert!(Ini::parse("[A][$i]\nB=1\n").is_locked("A", "B"));
        assert!(Ini::parse("[A]\nB[$i]=1\n").is_locked("A", "B"));
        assert!(!Ini::parse("[A]\nB=1\n[C][$i]\nB=1\n").is_locked("A", "B"));
    }
}
