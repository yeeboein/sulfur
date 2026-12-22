//! Sulfur's engine. No Qt in here, so everything can be tested without a desktop.
//!
//! * [`catalog`]: what the tools are (loaded from `core/tools/*.toml`)
//! * [`target`]: how one option is read and written
//! * [`engine`]: apply, roll back, undo and restore
//! * [`history`], [`profile`]: what was changed, and saved sets of changes

pub mod action;
pub mod api;
pub mod catalog;
pub mod choices;
pub mod context;
pub mod engine;
pub mod history;
pub mod ini;
pub mod live;
pub mod prefs;
pub mod profile;
pub mod program;
pub mod search;
pub mod shell;
pub mod shortcut;
pub mod target;
pub mod value;

pub use catalog::{Catalog, Kind, Opt, Risk, Scope, Tool};
pub use context::Context;
pub use engine::{Change, Engine};
