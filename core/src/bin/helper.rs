//! The only part of Sulfur that runs as root, started through polkit.
//!
//! Reads one JSON request on stdin and writes one JSON reply. It ignores the environment
//! and arguments, and only accepts options from its own built-in catalogue.

use std::io::Read;
use sulfur_core::{engine::{HelperReply, HelperRequest}, Catalog, Context, Engine};

fn main() {
    for (name, _) in std::env::vars_os() {
        std::env::remove_var(name);
    }
    std::env::set_var("PATH", "/usr/sbin:/usr/bin:/sbin:/bin");
    std::env::set_var("LC_ALL", "C.UTF-8");
    let result = (|| {
        let mut text = String::new();
        std::io::stdin().take(1 << 20).read_to_string(&mut text)?;
        let request: HelperRequest = serde_json::from_str(&text)?;
        let ctx = Context::from_env();
        Engine { ctx: &ctx, catalog: Catalog::get() }.handle_as_root(&request)
    })();
    let reply = match result {
        Ok(message) => HelperReply { error: None, message },
        Err(e) => HelperReply { error: Some(format!("{e:#}")), message: String::new() },
    };
    println!("{}", serde_json::to_string(&reply).expect("replies always serialise"));
}
