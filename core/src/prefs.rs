//! Sulfur's own preferences: favourites, light or dark, and so on.

use anyhow::Result;
use serde::{Deserialize, Serialize};

use crate::context::Context;
use crate::ini::write_atomic;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct Prefs {
    pub favourites: Vec<String>,
    pub recent: Vec<String>,
    /// "system", "light" or "dark"
    pub theme: String,
    pub seen_welcome: bool,
}

impl Prefs {
    pub fn load(ctx: &Context) -> Prefs {
        std::fs::read_to_string(ctx.config.join("sulfur/app.json"))
            .ok()
            .and_then(|t| serde_json::from_str(&t).ok())
            .unwrap_or_default()
    }

    pub fn save(&self, ctx: &Context) -> Result<()> {
        write_atomic(&ctx.config.join("sulfur/app.json"), &serde_json::to_string_pretty(self)?)
    }

    pub fn toggle_favourite(&mut self, tool: &str) {
        match self.favourites.iter().position(|f| f == tool) {
            Some(i) => drop(self.favourites.remove(i)),
            None => self.favourites.push(tool.to_owned()),
        }
    }

    pub fn visited(&mut self, tool: &str) {
        self.recent.retain(|t| t != tool);
        self.recent.insert(0, tool.to_owned());
        self.recent.truncate(8);
    }
}
