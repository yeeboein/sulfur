//! Converts between "Meta+Shift+Left" and Qt's key numbers.

use anyhow::{bail, Result};

const MODS: [(&str, i32); 4] = [("Meta", 0x1000_0000), ("Ctrl", 0x0400_0000), ("Alt", 0x0800_0000), ("Shift", 0x0200_0000)];

const KEYS: &[(&str, i32)] = &[
    ("Esc", 0x0100_0000), ("Tab", 0x0100_0001), ("Backtab", 0x0100_0002), ("Backspace", 0x0100_0003),
    ("Return", 0x0100_0004), ("Enter", 0x0100_0005), ("Ins", 0x0100_0006), ("Del", 0x0100_0007),
    ("Pause", 0x0100_0008), ("Print", 0x0100_0009), ("Home", 0x0100_0010), ("End", 0x0100_0011),
    ("Left", 0x0100_0012), ("Up", 0x0100_0013), ("Right", 0x0100_0014), ("Down", 0x0100_0015),
    ("PgUp", 0x0100_0016), ("PgDown", 0x0100_0017), ("Space", 0x20), ("Plus", 0x2b),
    ("Volume Down", 0x0100_0070), ("Volume Mute", 0x0100_0071), ("Volume Up", 0x0100_0072),
    ("Media Play", 0x0100_0080), ("Media Previous", 0x0100_0082), ("Media Next", 0x0100_0083),
    ("Launch Mail", 0x0100_00a0), ("Calculator", 0x0100_00cb), ("Sleep", 0x0102_0004),
];

pub fn parse(text: &str) -> Result<i32> {
    let mut code = 0;
    let mut rest = text.trim();
    while let Some((name, bits)) = MODS.iter().find(|(m, _)| rest.strip_prefix(m).is_some_and(|r| r.starts_with('+'))) {
        code |= bits;
        rest = &rest[name.len() + 1..];
    }
    if let Some((_, key)) = KEYS.iter().find(|(name, _)| name.eq_ignore_ascii_case(rest)) {
        return Ok(code | key);
    }
    if let Some(n) = rest.strip_prefix('F').and_then(|n| n.parse::<i32>().ok()).filter(|n| (1..=35).contains(n)) {
        return Ok(code | (0x0100_0030 + n - 1));
    }
    // Keys without a name here are written as numbers so that undo can still restore them.
    if let Some(n) = rest.strip_prefix("0x").and_then(|h| i32::from_str_radix(h, 16).ok()) {
        return Ok(code | n);
    }
    let mut chars = rest.chars();
    match (chars.next(), chars.next()) {
        (Some(c), None) if c.is_ascii_graphic() => Ok(code | c.to_ascii_uppercase() as i32),
        // Meta on its own, as used for opening the launcher.
        _ if text.trim() == "Meta" => Ok(MODS[0].1 | 0x0100_0022),
        _ => bail!("\"{text}\" isn't a key combination"),
    }
}

pub fn format(code: i32) -> String {
    let mut out = String::new();
    for (name, bits) in MODS {
        if code & bits != 0 {
            out.push_str(name);
            out.push('+');
        }
    }
    let key = code & 0x01ff_ffff;
    if key == 0x0100_0022 {
        return "Meta".into();
    }
    if let Some((name, _)) = KEYS.iter().find(|(_, k)| *k == key) {
        out.push_str(name);
    } else if (0x0100_0030..=0x0100_0052).contains(&key) {
        out.push_str(&format!("F{}", key - 0x0100_0030 + 1));
    } else if let Some(c) = u8::try_from(key).ok().filter(u8::is_ascii_graphic) {
        out.push(c as char);
    } else {
        out.push_str(&format!("0x{key:x}"));
    }
    out
}

/// Several combinations are separated by `; `. Empty means no shortcut.
pub fn parse_list(text: &str) -> Result<Vec<i32>> {
    text.split("; ").filter(|s| !s.trim().is_empty()).map(parse).collect()
}

pub fn format_list(codes: &[i32]) -> String {
    codes.iter().map(|c| format(*c)).collect::<Vec<_>>().join("; ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trips() {
        for s in ["Meta+Left", "Ctrl+Alt+T", "Meta+Shift+F12", "Print", "Meta++", "Meta", "Alt+Space", "Meta+;", "Volume Up"] {
            assert_eq!(format(parse(s).unwrap()), s.replace("++", "+Plus"), "{s}");
        }
        assert_eq!(parse("Ctrl+A").unwrap(), 0x0400_0041);
        assert!(parse("Meta+Banana").is_err());
        assert_eq!(parse_list("Meta+A; Meta+B").unwrap().len(), 2);
    }
}
