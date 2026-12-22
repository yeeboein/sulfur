//! Sulfur without the window: handy for scripts, and what the live tests drive.

use anyhow::{bail, Context as _, Result};
use sulfur_core::{history, profile, search, Change, Context, Engine};

const HELP: &str = "\
Usage: sulfur-cli <command>

  list [category]                    Show tools
  search <words>                     Find tools
  show <tool> [scope]                Show a tool's options and current values
  get <tool> <option> [scope]        Print one value
  set <tool> <option> <value> [scope]  Change one value
  reset <tool> [scope]               Restore a tool's defaults
  run <tool> <option>                Run an action
  history                            List changes
  undo [id]                          Undo a change (the latest by default)
  restore                            Put back everything Sulfur has changed
  profiles                           List saved profiles
  save <name> <category>...          Save a profile
  switch <name>                      Switch to a profile
  export <name> <file>               Write a profile to a file
  import <file>                      Add a profile from a file
  choices <source>                   List what's installed, such as fonts or icons
  catalog                            Print the whole catalogue as JSON

scope is a panel number (0, 1, ...) or AC, Battery or LowBattery.";

fn main() {
    if let Err(e) = run() {
        eprintln!("{e:#}");
        std::process::exit(1);
    }
}

fn run() -> Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    let ctx = Context::from_env();
    let engine = Engine::new(&ctx);
    let done = |a: sulfur_core::engine::Applied| {
        match a.id {
            Some(id) => println!("Done (change {id})"),
            None => println!("Done"),
        }
        a.notes.iter().for_each(|n| println!("{n}"));
    };
    match args[..] {
        ["list"] | ["list", _] => {
            for t in engine.catalog.tools.iter().filter(|t| args.get(1).is_none_or(|c| *c == t.category)) {
                println!("{:<24} {}", t.id, t.summary);
            }
        }
        ["search", ..] => {
            for t in search::search(engine.catalog, &args[1..].join(" ")) {
                println!("{:<24} {}", t.id, t.summary);
            }
        }
        ["show", tool] | ["show", tool, _] => {
            let t = engine.catalog.tool(tool)?;
            println!("{}\n{}", t.name, t.summary);
            if let Some(problem) = ctx.tool_problem(t) {
                println!("! {problem}");
            }
            for o in &t.options {
                let now = match engine.current(tool, &o.id, args.get(2).copied()) {
                    Ok((v, set)) => format!("{v}{}", if set { "" } else { " (default)" }),
                    Err(e) => format!("unavailable: {e:#}"),
                };
                println!("  {:<20} {:<40} {now}", o.id, o.label);
            }
        }
        ["get", tool, option] | ["get", tool, option, _] => println!("{}", engine.current(tool, option, args.get(3).copied())?.0),
        ["set", tool, option, value] | ["set", tool, option, value, _] => {
            if let Some(problem) = ctx.option_problem(engine.catalog.option(tool, option)?.1) {
                bail!(problem);
            }
            let change = Change { tool: tool.into(), option: option.into(), scope: args.get(4).map(|s| s.to_string()), value: Some(value.into()) };
            done(engine.apply(&[change], &engine.catalog.tool(tool)?.name)?);
        }
        ["reset", tool] | ["reset", tool, _] => done(engine.restore_defaults(engine.catalog.tool(tool)?, args.get(2).copied())?),
        ["run", tool, option] => {
            let (_, opt) = engine.catalog.option(tool, option)?;
            println!("{}", engine.run_action(opt.target.strip_prefix("action:").context("That's a setting, not an action")?)?);
        }
        ["history"] => {
            for e in history::load(&ctx)? {
                println!("{:>4}  {}{}", e.id, e.label, if e.undone { " (undone)" } else { "" });
            }
        }
        ["undo"] => {
            let id = history::load(&ctx)?.iter().rev().find(|e| !e.undone).context("There's nothing to undo")?.id;
            done(engine.undo(id)?);
        }
        ["undo", id] => done(engine.undo(id.parse()?)?),
        ["restore"] => done(engine.restore_original()?),
        ["profiles"] => profile::list(&ctx).iter().for_each(|p| println!("{}", p.name)),
        ["save", name, ..] if args.len() > 2 => {
            let categories: Vec<String> = args[2..].iter().map(|s| s.to_string()).collect();
            let p = profile::capture(&engine, name, "", &categories)?;
            profile::store(&ctx, &p)?;
            println!("Saved {} settings", p.settings.len());
        }
        ["switch", name] => {
            let p = profile::load(&ctx, name)?;
            let plan = profile::plan(&engine, &p, false);
            plan.skipped.iter().for_each(|s| println!("Skipped {s}"));
            plan.commands.iter().for_each(|s| println!("Not run without your say-so: {s}"));
            done(profile::switch(&engine, &p, false)?);
        }
        ["export", name, file] => profile::export(&ctx, name, file.as_ref())?,
        ["import", file] => {
            let p = profile::parse(&std::fs::read_to_string(file)?)?;
            profile::store(&ctx, &p)?;
            println!("Added {}", p.name);
        }
        ["choices", source] => println!("{}", serde_json::to_string(&sulfur_core::choices::list(&ctx, source))?),
        ["catalog"] => println!("{}", serde_json::to_string(engine.catalog)?),
        [] | ["help" | "--help" | "-h"] => println!("{HELP}"),
        ["--version"] => println!("sulfur {}", env!("CARGO_PKG_VERSION")),
        _ => bail!("{HELP}"),
    }
    Ok(())
}
