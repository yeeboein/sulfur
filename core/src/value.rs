//! Checks values against what an option accepts, and converts between the form shown
//! in the app and the form stored in config files.

use crate::catalog::{Kind, Opt};
use anyhow::{bail, ensure, Result};

/// `#rrggbb` or `#rrggbbaa`
pub fn parse_color(s: &str) -> Option<(u8, u8, u8, Option<u8>)> {
    let hex = s.strip_prefix('#')?;
    if !hex.is_ascii() || (hex.len() != 6 && hex.len() != 8) {
        return None;
    }
    let part = |i: usize| u8::from_str_radix(&hex[i..i + 2], 16).ok();
    let alpha = if hex.len() == 8 { Some(part(6)?) } else { None };
    Some((part(0)?, part(2)?, part(4)?, alpha))
}

/// Is `value` something this option accepts?
pub fn check(opt: &Opt, value: &str) -> Result<()> {
    let label = &opt.label;
    ensure!(!value.contains(['\0', '\n', '\r']), "{label}: line breaks aren't allowed");
    match opt.kind {
        Kind::Bool => ensure!(value == "true" || value == "false", "{label} must be on or off"),
        Kind::Int | Kind::Float => {
            let n: f64 = match value.parse() {
                Ok(n) => n,
                Err(_) => bail!("{label} must be a number"),
            };
            ensure!(n.is_finite(), "{label} must be a number");
            if opt.kind == Kind::Int {
                ensure!(value.parse::<i64>().is_ok(), "{label} must be a whole number");
            }
            let (min, max) = (opt.min.unwrap_or(f64::MIN), opt.max.unwrap_or(f64::MAX));
            ensure!(n >= min && n <= max, "{label} must be between {min} and {max}");
        }
        Kind::Enum => ensure!(opt.choices.iter().any(|c| c.value == value), "{label}: \"{value}\" isn't a choice"),
        Kind::Color => ensure!(parse_color(value).is_some(), "{label} must be a colour like #3daee9"),
        Kind::Font => {
            let mut parts = value.split(',');
            let family = parts.next().unwrap_or_default();
            let size = parts.next().and_then(|s| s.parse::<f64>().ok()).unwrap_or(0.0);
            ensure!(!family.trim().is_empty() && (4.0..=96.0).contains(&size), "{label} needs a font and a size from 4 to 96");
        }
        Kind::Text | Kind::Path | Kind::Dynamic | Kind::Keys => {
            ensure!(value.len() <= 4096, "{label} is too long");
            if let Some(pattern) = &opt.pattern {
                ensure!(matches(pattern, value), "{label}: \"{value}\" isn't valid here");
            }
        }
        Kind::Action => bail!("{label} is an action, not a setting"),
    }
    Ok(())
}

/// Small named checks, which are easier to audit than regular expressions.
fn matches(pattern: &str, value: &str) -> bool {
    let all = |ok: fn(char) -> bool| !value.is_empty() && value.chars().all(ok);
    match pattern {
        "hostname" => {
            all(|c| c.is_ascii_alphanumeric() || c == '-') && value.len() <= 63 && !value.starts_with('-') && !value.ends_with('-')
        }
        "name" => all(|c| c.is_alphanumeric() || " ._-+()".contains(c)) && !value.contains("..") && !value.starts_with('-'),
        "size" => {
            let digits = value.trim_end_matches(['K', 'M', 'G']);
            digits.len() + 1 >= value.len() && !digits.is_empty() && digits.chars().all(|c| c.is_ascii_digit())
        }
        "buttons" => value.chars().all(|c| "MSHIAXFBLNE_C".contains(c)),
        "resolution" => {
            value == "auto" || value.split_once('x').is_some_and(|(w, h)| [w, h].iter().all(|p| p.parse::<u16>().is_ok()))
        }
        "kernel" => value.chars().all(|c| c.is_ascii_alphanumeric() || " ._-=,:/".contains(c)),
        "number" => all(|c| c.is_ascii_digit()),
        "username" => all(|c| c.is_ascii_alphanumeric() || "._-".contains(c)) && !value.starts_with('-'),
        "file" => value.starts_with('/') && !value.contains("..") && all(|c| c.is_alphanumeric() || " ._-/+".contains(c)),
        "icon" => all(|c| c.is_alphanumeric() || " ._-/+".contains(c)),
        "locale" => all(|c| c.is_ascii_alphanumeric() || "_.@-".contains(c)),
        "command" => all(|c| c.is_ascii_alphanumeric() || "._-/ ".contains(c)),
        _ => false,
    }
}

/// App form -> stored form.
pub fn encode(opt: &Opt, value: &str) -> Result<String> {
    check(opt, value)?;
    Ok(match opt.kind {
        Kind::Bool => {
            let on = (value == "true") != opt.invert;
            if on { opt.on.clone() } else { opt.off.clone() }
        }
        Kind::Color if !opt.hex => {
            let (r, g, b, a) = parse_color(value).expect("checked above");
            match a {
                Some(a) => format!("{r},{g},{b},{a}"),
                None => format!("{r},{g},{b}"),
            }
        }
        Kind::Int | Kind::Float if opt.scale != 1.0 => trim_number(value.parse::<f64>()? * opt.scale),
        _ => value.to_owned(),
    })
}

/// Stored form -> app form. Values Sulfur doesn't recognise come back unchanged.
pub fn decode(opt: &Opt, raw: &str) -> String {
    match opt.kind {
        Kind::Bool => {
            let low = raw.to_ascii_lowercase();
            let on = raw == opt.on || (raw != opt.off && matches!(low.as_str(), "true" | "1" | "yes" | "on"));
            (on != opt.invert).to_string()
        }
        Kind::Color => {
            let parts: Vec<u8> = raw.split(',').filter_map(|p| p.trim().parse().ok()).collect();
            match parts[..] {
                [r, g, b] | [r, g, b, 255] => format!("#{r:02x}{g:02x}{b:02x}"),
                [r, g, b, a] => format!("#{r:02x}{g:02x}{b:02x}{a:02x}"),
                _ => raw.to_owned(),
            }
        }
        Kind::Int | Kind::Float if opt.scale != 1.0 => {
            raw.parse::<f64>().map_or_else(|_| raw.to_owned(), |n| trim_number(n / opt.scale))
        }
        _ => raw.to_owned(),
    }
}

fn trim_number(n: f64) -> String {
    let rounded = (n * 10_000.0).round() / 10_000.0;
    format!("{rounded}")
}
