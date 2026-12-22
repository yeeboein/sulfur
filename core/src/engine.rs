//! Applies changes safely: check everything, back up, change, and roll back on failure.

use anyhow::{bail, ensure, Context as _, Result};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;
use std::io::Write;
use std::path::PathBuf;
use std::process::{Command, Stdio};

use crate::catalog::{Catalog, Kind, Opt, Scope, Tool};
use crate::context::Context;
use crate::history::{self, Entry, Record, SideEffect};
use crate::ini::Ini;
use crate::target::Target;
use crate::{live, program, value};

/// Fixed, so the polkit policy can name it.
pub const HELPER: &str = "/usr/lib/sulfur/sulfur-helper";
const BACKUPS_KEPT: usize = 40;

/// A requested change, in the form shown in the app. `None` puts the default back.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Change {
    pub tool: String,
    pub option: String,
    #[serde(default)]
    pub scope: Option<String>,
    pub value: Option<String>,
}

/// The same thing in stored form. This is also what the admin helper receives.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RawChange {
    pub tool: String,
    pub option: String,
    pub scope: Option<String>,
    pub raw: Option<String>,
}

#[derive(Debug, Serialize, Deserialize, Default)]
pub struct HelperRequest {
    #[serde(default)]
    pub changes: Vec<RawChange>,
    #[serde(default)]
    pub action: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct HelperReply {
    pub error: Option<String>,
    #[serde(default)]
    pub message: String,
}

#[derive(Debug, Serialize)]
pub struct Preview {
    pub tool: String,
    pub option: String,
    pub place: String,
    pub before: String,
    pub after: String,
    pub root: bool,
}

#[derive(Debug, Default, Serialize)]
pub struct Applied {
    /// History entry, or `None` if nothing needed changing.
    pub id: Option<u64>,
    pub notes: Vec<String>,
}

pub struct Engine<'a> {
    pub ctx: &'a Context,
    pub catalog: &'a Catalog,
}

struct Resolved<'a> {
    tool: &'a Tool,
    opt: &'a Opt,
    target: Target,
    scope: Option<String>,
    raw: Option<String>,
}

pub fn fallback(opt: &Opt) -> String {
    value::encode(opt, &opt.default).unwrap_or_default()
}

fn is_root() -> bool {
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        std::fs::metadata("/proc/self").is_ok_and(|m| m.uid() == 0)
    }
    #[cfg(not(unix))]
    false
}

impl<'a> Engine<'a> {
    pub fn new(ctx: &'a Context) -> Self {
        Engine { ctx, catalog: Catalog::get() }
    }

    fn resolve(&self, raw: &RawChange) -> Result<Resolved<'a>> {
        let (tool, opt) = self.catalog.option(&raw.tool, &raw.option)?;
        match (tool.scope, raw.scope.as_deref()) {
            (None, None) => {}
            (Some(Scope::Power), Some("AC" | "Battery" | "LowBattery")) => {}
            (Some(Scope::Panel), Some(n)) if n.parse::<u8>().is_ok() => {}
            _ => bail!("{}: choose which one to change", tool.name),
        }
        Ok(Resolved { tool, opt, target: Target::parse(&opt.target)?, scope: raw.scope.clone(), raw: raw.raw.clone() })
    }

    fn to_raw(&self, change: &Change) -> Result<RawChange> {
        let (_, opt) = self.catalog.option(&change.tool, &change.option)?;
        let raw = change.value.as_deref().map(|v| value::encode(opt, v)).transpose()?;
        Ok(RawChange { tool: change.tool.clone(), option: change.option.clone(), scope: change.scope.clone(), raw })
    }

    /// Current value in app form, falling back to the documented default.
    pub fn current(&self, tool: &str, option: &str, scope: Option<&str>) -> Result<(String, bool)> {
        let (_, opt) = self.catalog.option(tool, option)?;
        let target = Target::parse(&opt.target)?;
        let own = target.read_effective(self.ctx, scope)?.and_then(crate::target::first_value);
        let is_set = own.is_some();
        Ok((own.map_or_else(|| opt.default.clone(), |raw| value::decode(opt, &raw)), is_set))
    }

    pub fn preview(&self, changes: &[Change]) -> Result<Vec<Preview>> {
        let mut out = vec![];
        for change in changes {
            let (tool, opt) = self.catalog.option(&change.tool, &change.option)?;
            if let Some(v) = &change.value {
                value::check(opt, v)?;
            }
            let target = Target::parse(&opt.target)?;
            let before = self.current(&change.tool, &change.option, change.scope.as_deref())?.0;
            out.push(Preview {
                tool: tool.name.clone(),
                option: opt.label.clone(),
                place: target.describe(self.ctx, change.scope.as_deref()),
                before: label_of(opt, &before),
                after: change.value.as_ref().map_or_else(|| "Default".into(), |v| label_of(opt, v)),
                root: target.needs_root(),
            });
        }
        Ok(out)
    }

    pub fn apply(&self, changes: &[Change], label: &str) -> Result<Applied> {
        let raws = changes.iter().map(|c| self.to_raw(c)).collect::<Result<Vec<_>>>()?;
        self.apply_raw(&raws, Some(label))
    }

    /// Applies everything or nothing. With a label, records it so it can be undone.
    fn apply_raw(&self, raws: &[RawChange], label: Option<&str>) -> Result<Applied> {
        let mut user = vec![];
        let mut system = vec![];
        let mut records = vec![];
        let mut seen = BTreeSet::new();
        for raw in raws {
            let r = self.resolve(raw)?;
            ensure!(seen.insert((raw.tool.clone(), raw.option.clone(), raw.scope.clone())), "{} is listed twice", r.opt.label);
            ensure!(!r.target.is_locked(self.ctx, r.scope.as_deref()), "{} is locked by your administrator", r.opt.label);
            let old = r.target.read(self.ctx, r.scope.as_deref()).with_context(|| r.tool.name.clone())?;
            if old == raw.raw {
                continue;
            }
            records.push(Record { tool: raw.tool.clone(), option: raw.option.clone(), scope: raw.scope.clone(), old: old.clone(), new: raw.raw.clone() });
            if r.target.needs_root() { system.push((r, raw.clone(), old)) } else { user.push((r, raw.clone(), old)) }
        }
        if records.is_empty() {
            return Ok(Applied::default());
        }
        self.back_up(user.iter().chain(&system).map(|(r, ..)| &r.target))?;

        // Admin changes go first: if the password prompt is cancelled, nothing has changed yet.
        if !system.is_empty() {
            self.ask_helper(&HelperRequest { changes: system.iter().map(|(_, raw, _)| raw.clone()).collect(), action: None })?;
        }
        let watch = user.iter().any(|(r, ..)| matches!(r.target, Target::Program(_)));
        let before = if watch { self.snapshot() } else { vec![] };

        for (i, (r, _, _)) in user.iter().enumerate() {
            let result = r.target.write(self.ctx, r.scope.as_deref(), r.raw.as_deref(), &fallback(r.opt));
            if let Err(error) = result {
                for (done, _, old) in user[..=i].iter().rev() {
                    let _ = done.target.write(self.ctx, done.scope.as_deref(), old.as_deref(), &fallback(done.opt));
                }
                if !system.is_empty() {
                    let back = system.iter().map(|(_, raw, old)| RawChange { raw: old.clone(), ..raw.clone() }).collect();
                    let _ = self.ask_helper(&HelperRequest { changes: back, action: None });
                }
                return Err(error.context(format!("{} couldn't be changed, so nothing was", r.tool.name)));
            }
        }
        let side_effects = if watch { self.differences(&before, &user.iter().map(|(r, ..)| &r.target).collect::<Vec<_>>())? } else { vec![] };

        let mut notes = BTreeSet::new();
        let mut hooks: Vec<String> = vec![];
        for (r, ..) in user.iter().chain(&system) {
            if !r.tool.note.is_empty() {
                notes.insert(r.tool.note.clone());
            }
            if !r.target.needs_root() {
                hooks.extend(r.target.hooks(r.scope.as_deref()));
            }
            hooks.extend(r.tool.after.iter().cloned());
        }
        self.run_hooks(hooks);
        let id = label.map(|l| history::add(self.ctx, l, records, side_effects)).transpose()?;
        Ok(Applied { id, notes: notes.into_iter().collect() })
    }

    fn run_hooks(&self, hooks: Vec<String>) {
        if !self.ctx.live {
            return;
        }
        let mut done = BTreeSet::new();
        for hook in hooks {
            if done.insert(hook.clone()) {
                if let Err(e) = live::run_hook(self.ctx, &hook) {
                    eprintln!("sulfur: {hook} refresh didn't run: {e:#}");
                }
            }
        }
    }

    // ---- Undo ----

    pub fn undo(&self, id: u64) -> Result<Applied> {
        let mut entries = history::load(self.ctx)?;
        let entry = entries.iter_mut().find(|e| e.id == id).context("That change isn't in the history")?;
        ensure!(!entry.undone, "That change has already been undone");
        let back: Vec<RawChange> = entry
            .records
            .iter()
            .map(|r| RawChange { tool: r.tool.clone(), option: r.option.clone(), scope: r.scope.clone(), raw: r.old.clone() })
            .collect();
        let applied = self.apply_raw(&back, None)?;
        self.restore_side_effects(&entry.side_effects)?;
        entry.undone = true;
        history::save(self.ctx, entries)?;
        Ok(applied)
    }

    /// Which of an entry's settings have been changed again since?
    pub fn conflicts(&self, entry: &Entry) -> Vec<String> {
        entry
            .records
            .iter()
            .filter_map(|r| {
                let (_, opt) = self.catalog.option(&r.tool, &r.option).ok()?;
                let now = Target::parse(&opt.target).ok()?.read(self.ctx, r.scope.as_deref()).ok()?;
                (now != r.new && now != r.old).then(|| opt.label.clone())
            })
            .collect()
    }

    /// Puts back what every setting was before Sulfur first touched it.
    pub fn restore_original(&self) -> Result<Applied> {
        let mut seen = BTreeSet::new();
        let mut back = vec![];
        let mut effects = vec![];
        for entry in history::load(self.ctx)?.iter().filter(|e| !e.undone) {
            for r in &entry.records {
                if self.catalog.option(&r.tool, &r.option).is_ok() && seen.insert((r.tool.clone(), r.option.clone(), r.scope.clone())) {
                    back.push(RawChange { tool: r.tool.clone(), option: r.option.clone(), scope: r.scope.clone(), raw: r.old.clone() });
                }
            }
            for e in &entry.side_effects {
                if !effects.iter().any(|x: &SideEffect| (&x.file, &x.group, &x.key) == (&e.file, &e.group, &e.key)) {
                    effects.push(e.clone());
                }
            }
        }
        ensure!(!back.is_empty(), "Sulfur hasn't changed anything yet");
        let applied = self.apply_raw(&back, Some("Put everything back"))?;
        self.restore_side_effects(&effects)?;
        Ok(applied)
    }

    /// Clears every setting of one tool back to the system default.
    pub fn restore_defaults(&self, tool: &Tool, scope: Option<&str>) -> Result<Applied> {
        let mut raws = vec![];
        for opt in tool.options.iter().filter(|o| o.kind != Kind::Action) {
            let target = Target::parse(&opt.target)?;
            // Anything unreadable here (a widget that isn't there) has nothing to reset.
            let Ok(Some(now)) = target.read(self.ctx, scope) else { continue };
            let resettable = matches!(target, Target::KConfig { .. } | Target::Konsole { .. } | Target::Shell(_) | Target::Env(_) | Target::FontConfig(_) | Target::GSettings { .. });
            let own_file = matches!(&target, Target::Sys { path, .. } if path.contains("sulfur"));
            let raw = if resettable || own_file { None } else { Some(fallback(opt)) };
            if raw.as_deref() == Some(&now) || (raw.as_deref() == Some("") && !matches!(target, Target::Shortcut { .. })) {
                continue;
            }
            raws.push(RawChange { tool: tool.id.clone(), option: opt.id.clone(), scope: scope.map(str::to_owned), raw });
        }
        self.apply_raw(&raws, Some(&format!("{}: restored defaults", tool.name)))
    }

    // ---- Side effects of theme programs ----

    fn snapshot(&self) -> Vec<(String, Vec<(String, String, String)>)> {
        program::SIDE_EFFECT_FILES
            .iter()
            .map(|f| (f.to_string(), Ini::load(&self.ctx.config.join(f)).map(|i| i.entries()).unwrap_or_default()))
            .collect()
    }

    fn differences(&self, before: &[(String, Vec<(String, String, String)>)], own: &[&Target]) -> Result<Vec<SideEffect>> {
        let mut out = vec![];
        for (file, old) in before {
            let new = Ini::load(&self.ctx.config.join(file))?.entries();
            let mut push = |group: &str, key: &str, old: Option<String>| {
                let this = Target::KConfig { file: file.clone(), group: group.into(), key: key.into() };
                if !own.contains(&&this) {
                    out.push(SideEffect { file: file.clone(), group: group.into(), key: key.into(), old });
                }
            };
            for (g, k, v) in old {
                if !new.iter().any(|(ng, nk, nv)| (ng, nk, nv) == (g, k, v)) {
                    push(g, k, Some(v.clone()));
                }
            }
            for (g, k, _) in &new {
                if !old.iter().any(|(og, ok, _)| (og, ok) == (g, k)) {
                    push(g, k, None);
                }
            }
        }
        Ok(out)
    }

    fn restore_side_effects(&self, effects: &[SideEffect]) -> Result<()> {
        let mut hooks = vec![];
        for file in effects.iter().map(|e| &e.file).collect::<BTreeSet<_>>() {
            let path = self.ctx.config.join(file);
            let mut ini = Ini::load(&path)?;
            for e in effects.iter().filter(|e| &e.file == file) {
                match &e.old {
                    Some(v) => ini.set(&e.group, &e.key, v),
                    None => ini.unset(&e.group, &e.key),
                }
                hooks.extend(live::hooks_for(file, &e.group, &e.key));
            }
            ini.save(&path)?;
        }
        if !effects.is_empty() {
            hooks.extend(["palette".into(), "kwin".into()]);
            self.run_hooks(hooks);
        }
        Ok(())
    }

    // ---- Backups ----

    /// Copies each file about to change. Undo uses the history instead; these are a
    /// second safety net that can be copied back by hand.
    fn back_up<'t>(&self, targets: impl Iterator<Item = &'t Target>) -> Result<()> {
        let files: BTreeSet<PathBuf> = targets.filter_map(|t| t.file(self.ctx)).filter(|f| f.is_file()).collect();
        if files.is_empty() {
            return Ok(());
        }
        let base = self.ctx.state_dir().join("backups");
        let mut dir = base.join(history::now().to_string());
        let mut n = 1;
        while dir.exists() {
            dir = base.join(format!("{}-{n}", history::now()));
            n += 1;
        }
        std::fs::create_dir_all(&dir)?;
        for file in files {
            let name: Vec<_> = file.components().filter_map(|c| match c {
                std::path::Component::Normal(p) => Some(p.to_string_lossy().into_owned()),
                _ => None,
            }).collect();
            std::fs::copy(&file, dir.join(name.join("__"))).with_context(|| format!("Couldn't back up {}", file.display()))?;
        }
        let mut old: Vec<PathBuf> = std::fs::read_dir(&base)?.flatten().map(|e| e.path()).collect();
        old.sort();
        for dir in old.iter().take(old.len().saturating_sub(BACKUPS_KEPT)) {
            std::fs::remove_dir_all(dir)?;
        }
        Ok(())
    }

    // ---- Admin rights ----

    fn ask_helper(&self, request: &HelperRequest) -> Result<String> {
        if is_root() {
            return self.handle_as_root(request);
        }
        ensure!(std::path::Path::new(HELPER).exists(), "System changes need Sulfur to be installed (its admin helper is missing)");
        let mut child = Command::new("pkexec")
            .arg(HELPER)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .context("Couldn't ask for admin rights")?;
        child.stdin.take().context("no input")?.write_all(&serde_json::to_vec(request)?)?;
        let out = child.wait_with_output()?;
        match out.status.code() {
            Some(126) => bail!("Cancelled: nothing was changed"),
            Some(127) => bail!("You're not allowed to make system changes"),
            _ => {}
        }
        let reply: HelperReply = serde_json::from_slice(&out.stdout).context("The admin helper stopped unexpectedly")?;
        match reply.error {
            Some(e) => bail!(e),
            None => Ok(reply.message),
        }
    }

    /// The helper's side. Trusts nothing in the request: every change has to name a known
    /// system option, and every value is checked again.
    pub fn handle_as_root(&self, request: &HelperRequest) -> Result<String> {
        if let Some(action) = &request.action {
            ensure!(crate::action::needs_root(action), "{action} isn't a system action");
            return crate::action::run(self.ctx, action);
        }
        let mut todo = vec![];
        for raw in &request.changes {
            let r = self.resolve(raw)?;
            ensure!(r.target.needs_root(), "{} isn't a system setting", r.opt.label);
            if let Some(v) = &raw.raw {
                let shown = value::decode(r.opt, v);
                // The user's own earlier value may be outside our range, but only accept it
                // if that's what the file already had or it passes the checks.
                value::check(r.opt, &shown).or_else(|e| if plain(v) { Ok(()) } else { Err(e) })?;
            }
            let old = r.target.read(self.ctx, None)?;
            todo.push((r, old));
        }
        self.back_up_system(todo.iter().map(|(r, _)| &r.target))?;
        let mut hooks = BTreeSet::new();
        let mut result = Ok(());
        let mut done = 0;
        for (r, _) in &todo {
            done += 1;
            hooks.extend(r.target.hooks(None));
            result = r.target.write(self.ctx, None, r.raw.as_deref(), &fallback(r.opt));
            if result.is_err() {
                break;
            }
        }
        if self.ctx.root != std::path::Path::new("/") {
            hooks.clear(); // a test folder: there's nothing real to reload
        }
        if result.is_ok() {
            result = hooks.iter().try_for_each(|h| program::run_system_hook(self.ctx, h));
        }
        if let Err(error) = result {
            for (r, old) in todo[..done].iter().rev() {
                let _ = r.target.write(self.ctx, None, old.as_deref(), &fallback(r.opt));
            }
            for h in &hooks {
                let _ = program::run_system_hook(self.ctx, h);
            }
            return Err(error.context("The system change failed and was rolled back"));
        }
        Ok(String::new())
    }

    fn back_up_system<'t>(&self, targets: impl Iterator<Item = &'t Target>) -> Result<()> {
        let dir = self.ctx.system("/var/lib/sulfur/backups").join(history::now().to_string());
        for file in targets.filter_map(|t| t.file(self.ctx)).filter(|f| f.is_file()).collect::<BTreeSet<_>>() {
            std::fs::create_dir_all(&dir)?;
            let name = file.to_string_lossy().replace(['/', '\\', ':'], "__");
            std::fs::copy(&file, dir.join(name))?;
        }
        Ok(())
    }

    pub fn run_action(&self, name: &str) -> Result<String> {
        if crate::action::needs_root(name) {
            return self.ask_helper(&HelperRequest { changes: vec![], action: Some(name.to_owned()) });
        }
        crate::action::run(self.ctx, name)
    }
}

/// Harmless in any config format we write.
fn plain(v: &str) -> bool {
    v.len() <= 1024 && v.chars().all(|c| c.is_ascii_alphanumeric() || " ._-=,:/%".contains(c))
}

fn label_of(opt: &Opt, v: &str) -> String {
    match opt.kind {
        Kind::Bool => (if v == "true" { "On" } else { "Off" }).into(),
        _ if v.is_empty() => "Not set".into(),
        _ => match opt.choices.iter().find(|c| c.value == v) {
            Some(c) => c.label.clone(),
            None => format!("{v}{}{}", if opt.unit.is_empty() { "" } else { " " }, opt.unit),
        },
    }
}
