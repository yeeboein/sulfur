//! A record of every change, which is what makes undo possible.

use anyhow::{Context as _, Result};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

use crate::context::Context;
use crate::ini::write_atomic;

/// One stored value, before and after. `None` means it wasn't set.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Record {
    pub tool: String,
    pub option: String,
    pub scope: Option<String>,
    pub old: Option<String>,
    pub new: Option<String>,
}

/// A config key that something like a global theme changed along the way.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SideEffect {
    pub file: String,
    pub group: String,
    pub key: String,
    pub old: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Entry {
    pub id: u64,
    /// Seconds since 1970.
    pub time: u64,
    pub label: String,
    pub records: Vec<Record>,
    #[serde(default)]
    pub side_effects: Vec<SideEffect>,
    #[serde(default)]
    pub undone: bool,
}

const KEEP: usize = 500;

fn path(ctx: &Context) -> PathBuf {
    ctx.state_dir().join("history.json")
}

/// Oldest first.
pub fn load(ctx: &Context) -> Result<Vec<Entry>> {
    match std::fs::read_to_string(path(ctx)) {
        Ok(text) => serde_json::from_str(&text).context("The change history is damaged"),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(vec![]),
        Err(e) => Err(e.into()),
    }
}

pub fn save(ctx: &Context, mut entries: Vec<Entry>) -> Result<()> {
    if entries.len() > KEEP {
        entries.drain(..entries.len() - KEEP);
    }
    write_atomic(&path(ctx), &serde_json::to_string(&entries)?)
}

pub fn now() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs())
}

pub fn add(ctx: &Context, label: &str, records: Vec<Record>, side_effects: Vec<SideEffect>) -> Result<u64> {
    let mut entries = load(ctx)?;
    let id = entries.last().map_or(1, |e| e.id + 1);
    entries.push(Entry { id, time: now(), label: label.to_owned(), records, side_effects, undone: false });
    save(ctx, entries)?;
    Ok(id)
}
