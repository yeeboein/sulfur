//! Shell tweaks for bash, zsh and fish.
//!
//! Choices are kept in one JSON file. From it, Sulfur writes one small script per shell
//! and adds a single marked line to the shell's own startup file to load it.

use anyhow::{Context as _, Result};
use std::{collections::BTreeMap, fs, path::PathBuf};

use crate::catalog::{Catalog, Kind};
use crate::context::Context;
use crate::ini::write_atomic;
use crate::target::Target;

const MARK: &str = "# Added by Sulfur";
const SHELLS: [&str; 3] = ["bash", "zsh", "fish"];

fn dir(ctx: &Context) -> PathBuf {
    ctx.config.join("sulfur/shell")
}

pub fn state_file(ctx: &Context) -> PathBuf {
    dir(ctx).join("settings.json")
}

fn load(ctx: &Context) -> Result<BTreeMap<String, String>> {
    match fs::read_to_string(state_file(ctx)) {
        Ok(text) => serde_json::from_str(&text).context("Sulfur's shell settings are damaged"),
        Err(_) => Ok(BTreeMap::new()),
    }
}

pub fn read(ctx: &Context, id: &str) -> Result<Option<String>> {
    Ok(load(ctx)?.remove(id))
}

pub fn write(ctx: &Context, id: &str, value: Option<&str>) -> Result<()> {
    let mut state = load(ctx)?;
    match value {
        Some(v) => state.insert(id.to_owned(), v.to_owned()),
        None => state.remove(id),
    };
    for shell in SHELLS {
        let script = dir(ctx).join(format!("sulfur.{shell}"));
        let rc = match shell {
            "bash" => ctx.home.join(".bashrc"),
            "zsh" => ctx.home.join(".zshrc"),
            _ => ctx.config.join("fish/config.fish"),
        };
        let body = render(&state, shell);
        // Don't create startup files for shells that aren't used.
        let used = rc.exists() || shell == "bash" || ctx.find_program(shell).is_some() && rc.parent().is_some_and(|p| p.exists());
        if body.is_empty() || !used {
            unhook(&rc)?;
            if script.exists() {
                fs::remove_file(&script)?;
            }
        } else {
            write_atomic(&script, &format!("# Written by Sulfur. Changes here are overwritten.\n{body}"))?;
            hook(&rc, &script.to_string_lossy())?;
        }
    }
    if state.is_empty() {
        if state_file(ctx).exists() {
            fs::remove_file(state_file(ctx))?;
        }
        return Ok(());
    }
    write_atomic(&state_file(ctx), &(serde_json::to_string_pretty(&state)? + "\n"))
}

fn hook(rc: &PathBuf, script: &str) -> Result<()> {
    let text = fs::read_to_string(rc).unwrap_or_default();
    if text.contains(MARK) {
        return Ok(());
    }
    let gap = if text.is_empty() || text.ends_with('\n') { "" } else { "\n" };
    let quoted = quote(script);
    write_atomic(rc, &format!("{text}{gap}test -f {quoted} && . {quoted} {MARK}\n"))
}

fn unhook(rc: &PathBuf) -> Result<()> {
    let Ok(text) = fs::read_to_string(rc) else { return Ok(()) };
    if !text.contains(MARK) {
        return Ok(());
    }
    let kept: String = text.lines().filter(|l| !l.ends_with(MARK)).map(|l| format!("{l}\n")).collect();
    if kept.is_empty() {
        return Ok(fs::remove_file(rc)?);
    }
    write_atomic(rc, &kept)
}

/// Single quotes work the same way in all three shells except for embedded quotes.
pub fn quote(text: &str) -> String {
    format!("'{}'", text.replace('\'', "'\"'\"'"))
}

fn render(state: &BTreeMap<String, String>, shell: &str) -> String {
    let mut out = String::new();
    for tool in &Catalog::get().tools {
        for opt in &tool.options {
            let Ok(Target::Shell(id)) = Target::parse(&opt.target) else { continue };
            let (Some(value), Some(code)) = (state.get(&id), opt.snippet.get(shell).or_else(|| opt.snippet.get("all"))) else {
                continue;
            };
            if opt.kind == Kind::Bool && value != "true" {
                continue;
            }
            // Free text is always quoted; everything else has been checked against a fixed list or range.
            let value = if matches!(opt.kind, Kind::Text | Kind::Path) { quote(value) } else { value.clone() };
            out.push_str(&code.replace("{value}", &value));
            out.push('\n');
        }
    }
    out.push_str(&prompt(state, shell));
    out
}

/// Builds the prompt from the separate prompt options.
fn prompt(state: &BTreeMap<String, String>, shell: &str) -> String {
    let get = |k: &str| state.get(k).map(String::as_str);
    let style = get("prompt-style").unwrap_or("off");
    if style == "off" {
        return String::new();
    }
    let on = |k: &str, default: bool| get(k).map_or(default, |v| v == "true");
    let color = get("prompt-color").unwrap_or("cyan");
    let code = ["black", "red", "green", "yellow", "blue", "magenta", "cyan", "white"].iter().position(|c| *c == color).unwrap_or(6);
    let symbol = get("prompt-symbol").unwrap_or("❯");
    let (user, git, time) = (on("prompt-user", false), on("prompt-git", true), on("prompt-time", false));
    let newline = style == "two-line";
    let git_cmd = "git symbolic-ref --short HEAD 2>/dev/null";
    match shell {
        "bash" => {
            let paint = |c: usize, s: &str| format!("\\[\\e[1;3{c}m\\]{s}\\[\\e[0m\\]");
            let mut p = String::new();
            if time { p += "\\[\\e[2m\\]\\A\\[\\e[0m\\] "; }
            if user { p += &(paint(2, "\\u@\\h") + " "); }
            p += &paint(code, if style == "minimal" { "\\W" } else { "\\w" });
            if git { p += &format!("\\[\\e[2m\\]$(b=$({git_cmd}) && printf ' %s' \"$b\")\\[\\e[0m\\]"); }
            p += if newline { "\\n" } else { " " };
            p += &(paint(code, symbol) + " ");
            format!("PS1={}\n", quote(&p))
        }
        "zsh" => {
            let mut p = String::new();
            if time { p += "%F{8}%T%f "; }
            if user { p += "%F{2}%n@%m%f "; }
            p += &format!("%B%F{{{code}}}{}%f%b", if style == "minimal" { "%1~" } else { "%~" });
            if git { p += &format!("%F{{8}}$(b=$({git_cmd}) && printf ' %s' \"$b\")%f"); }
            p += if newline { "\n" } else { " " };
            p += &format!("%B%F{{{code}}}{symbol}%f%b ");
            format!("setopt PROMPT_SUBST\nPROMPT={}\n", quote(&p))
        }
        _ => {
            let mut p = String::from("function fish_prompt\n");
            if time { p += "  set_color brblack; date '+%H:%M ' | tr -d '\\n'\n"; }
            if user { p += "  set_color green; printf '%s@%s ' $USER (prompt_hostname)\n"; }
            let path = if style == "minimal" { "(basename (prompt_pwd))" } else { "(prompt_pwd)" };
            p += &format!("  set_color --bold {color}; printf '%s' {path}\n");
            if git { p += &format!("  set -l b ({git_cmd}); and begin; set_color normal; set_color brblack; printf ' %s' $b; end\n"); }
            p += &format!("  set_color --bold {color}; printf '{}{symbol} '; set_color normal\nend\n", if newline { "\\n" } else { " " });
            p
        }
    }
}
