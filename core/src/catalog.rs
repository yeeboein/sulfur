//! The tool catalogue. Each `core/tools/*.toml` file is one category; adding a tool
//! normally means adding a few lines there and nothing else.

use crate::target::Target;
use anyhow::{bail, ensure, Context as _, Result};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashSet};
use std::sync::OnceLock;

macro_rules! tool_files {
    ($($name:literal),* $(,)?) => { &[$(($name, include_str!(concat!("../tools/", $name, ".toml")))),*] };
}

/// In sidebar order.
const FILES: &[(&str, &str)] = tool_files![
    "looks", "windows", "effects", "panels", "desktop", "input", "shortcuts", "terminal",
    "files", "login", "boot", "power", "performance", "privacy", "system",
];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum Risk {
    /// Cosmetic or trivially reversible.
    #[default]
    Safe,
    /// Could be inconvenient. Explained, and confirmed before applying.
    Caution,
    /// Could stop the computer starting or lock someone out. Needs recovery steps.
    Danger,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Kind { Bool, Int, Float, Enum, Color, Font, Text, Path, Dynamic, Keys, Action }

/// Options that exist once per panel or per power state rather than once overall.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Scope { Panel, Power }

/// Written as `"value|Label"` in the tool files.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(try_from = "String")]
pub struct Choice {
    pub value: String,
    pub label: String,
}

impl TryFrom<String> for Choice {
    type Error = String;
    fn try_from(text: String) -> Result<Self, String> {
        let (value, label) = text.split_once('|').ok_or_else(|| format!("choice \"{text}\" needs a label"))?;
        Ok(Choice { value: value.into(), label: label.into() })
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Opt {
    pub id: String,
    pub label: String,
    #[serde(default)]
    pub help: String,
    pub kind: Kind,
    /// See [`Target`] for the syntax.
    pub target: String,
    /// What the system does when the setting is absent, in app form.
    #[serde(default)]
    pub default: String,
    pub min: Option<f64>,
    pub max: Option<f64>,
    pub step: Option<f64>,
    #[serde(default)]
    pub unit: String,
    #[serde(default)]
    pub choices: Vec<Choice>,
    /// For `kind = "dynamic"`: which installed things to list (see `choices.rs`).
    #[serde(default)]
    pub source: String,
    /// Named check for free text (see `value.rs`).
    pub pattern: Option<String>,
    /// The stored setting means the opposite of the label.
    #[serde(default)]
    pub invert: bool,
    #[serde(default = "yes")]
    pub on: String,
    #[serde(default = "no")]
    pub off: String,
    /// Stored value = shown value x scale.
    #[serde(default = "one")]
    pub scale: f64,
    /// Colours are stored as #hex rather than r,g,b.
    #[serde(default)]
    pub hex: bool,
    /// Runs as a command, so imported profiles must not set it silently.
    #[serde(default)]
    pub runs_code: bool,
    /// An action that deletes something for good, so Sulfur asks first.
    #[serde(default)]
    pub permanent: bool,
    /// Shell code per shell, for `shell:` targets. `{value}` is replaced.
    #[serde(default)]
    pub snippet: BTreeMap<String, String>,
    /// Why this key isn't in KDE's published schema, if it isn't.
    #[serde(default)]
    pub unlisted: String,
    /// Filled in from the schema: Plasma (or app) versions that have this setting.
    /// Tool files may set `since` themselves when an older version has it but gets it wrong.
    #[serde(default)]
    pub since: Option<String>,
    #[serde(skip_deserializing)]
    pub until: Option<String>,
}

fn yes() -> String { "true".into() }
fn no() -> String { "false".into() }
fn one() -> f64 { 1.0 }

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Tool {
    pub id: String,
    pub name: String,
    pub summary: String,
    pub icon: String,
    #[serde(default)]
    pub keywords: Vec<String>,
    #[serde(default)]
    pub risk: Risk,
    #[serde(default)]
    pub warning: String,
    /// How to get back if things go wrong and Sulfur can't be opened.
    #[serde(default)]
    pub recovery: String,
    /// Shown after applying, e.g. "Log out to see this".
    #[serde(default)]
    pub note: String,
    /// Programs that must be installed.
    #[serde(default)]
    pub requires: Vec<String>,
    /// Only makes sense on "wayland" or "x11".
    pub session: Option<String>,
    pub scope: Option<Scope>,
    /// Extra hooks to run after applying (see `live.rs` and `program.rs`).
    #[serde(default)]
    pub after: Vec<String>,
    /// Built-in visual preview to show.
    #[serde(default)]
    pub preview: String,
    #[serde(default)]
    pub options: Vec<Opt>,
    #[serde(skip_deserializing)]
    pub category: String,
    #[serde(skip_deserializing)]
    pub root: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Category {
    #[serde(skip_deserializing)]
    pub id: String,
    pub name: String,
    pub icon: String,
    pub summary: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct File {
    category: Category,
    #[serde(rename = "tool", default)]
    tools: Vec<Tool>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct SchemaEntry {
    #[serde(rename = "type")]
    pub kind: String,
    pub default: Option<String>,
    #[serde(default)]
    pub choices: Vec<String>,
    pub since: String,
    pub until: Option<String>,
}

/// KDE's published settings, generated by `scripts/update_schema.py`.
pub fn schema() -> &'static BTreeMap<String, SchemaEntry> {
    static SCHEMA: OnceLock<BTreeMap<String, SchemaEntry>> = OnceLock::new();
    SCHEMA.get_or_init(|| {
        serde_json::from_str(include_str!("../../data/kde-schema.json")).expect("bundled schema is valid")
    })
}

#[derive(Debug, Serialize)]
pub struct Catalog {
    pub categories: Vec<Category>,
    pub tools: Vec<Tool>,
}

impl Catalog {
    /// The bundled catalogue. It is checked by tests, so failure here is a build mistake.
    pub fn get() -> &'static Catalog {
        static CATALOG: OnceLock<Catalog> = OnceLock::new();
        CATALOG.get_or_init(|| Catalog::load(FILES).expect("bundled tools are valid"))
    }

    pub fn load(files: &[(&str, &str)]) -> Result<Catalog> {
        let mut catalog = Catalog { categories: vec![], tools: vec![] };
        let mut seen = HashSet::new();
        for (id, text) in files {
            let file: File = toml::from_str(text).with_context(|| format!("tools/{id}.toml"))?;
            catalog.categories.push(Category { id: id.to_string(), ..file.category });
            for mut tool in file.tools {
                tool.category = id.to_string();
                prepare(&mut tool).with_context(|| format!("tools/{id}.toml: {}", tool.id))?;
                ensure!(seen.insert(tool.id.clone()), "tool id {} is used twice", tool.id);
                catalog.tools.push(tool);
            }
        }
        Ok(catalog)
    }

    pub fn tool(&self, id: &str) -> Result<&Tool> {
        self.tools.iter().find(|t| t.id == id).with_context(|| format!("There's no tool called \"{id}\""))
    }

    pub fn option(&self, tool: &str, option: &str) -> Result<(&Tool, &Opt)> {
        let t = self.tool(tool)?;
        let o = t.options.iter().find(|o| o.id == option);
        Ok((t, o.with_context(|| format!("\"{}\" has no option \"{option}\"", t.name))?))
    }
}

/// Validates one tool and fills in the derived fields.
fn prepare(tool: &mut Tool) -> Result<()> {
    ensure!(!tool.options.is_empty(), "has no options");
    ensure!(tool.risk == Risk::Safe || !tool.warning.is_empty(), "is risky but has no warning");
    ensure!(tool.risk != Risk::Danger || !tool.recovery.is_empty(), "is dangerous but has no recovery steps");
    let mut ids = HashSet::new();
    for opt in &mut tool.options {
        ensure!(ids.insert(opt.id.clone()), "option {} is used twice", opt.id);
        let target = Target::parse(&opt.target).with_context(|| opt.id.clone())?;
        tool.root |= target.needs_root();
        match opt.kind {
            Kind::Enum => ensure!(opt.choices.len() > 1, "{} needs choices", opt.id),
            Kind::Dynamic => ensure!(!opt.source.is_empty(), "{} needs a source", opt.id),
            Kind::Int | Kind::Float => ensure!(opt.min.is_some() && opt.max.is_some(), "{} needs a range", opt.id),
            Kind::Text => {
                if target.needs_root() && opt.pattern.is_none() {
                    bail!("{} is free text run as root, so it needs a pattern", opt.id);
                }
            }
            _ => {}
        }
        if opt.kind != Kind::Action && !opt.default.is_empty() {
            crate::value::check(opt, &opt.default).with_context(|| format!("default of {}", opt.id))?;
        }
        if let Some(entry) = target.schema_key(tool.scope).and_then(|k| schema().get(&k)) {
            opt.since.get_or_insert_with(|| entry.since.clone());
            opt.until = entry.until.clone();
        }
    }
    Ok(())
}
