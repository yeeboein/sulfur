//! Ranked search over names, keywords and individual options, forgiving one typo.

use crate::catalog::{Catalog, Tool};

pub fn search<'a>(catalog: &'a Catalog, query: &str) -> Vec<&'a Tool> {
    let words: Vec<String> = query.to_lowercase().split_whitespace().map(str::to_owned).collect();
    if words.is_empty() {
        return vec![];
    }
    let mut hits: Vec<(u32, &Tool)> = catalog
        .tools
        .iter()
        .filter_map(|t| {
            let mut total = 0;
            for word in &words {
                total += score(catalog, t, word)?;
            }
            Some((total, t))
        })
        .collect();
    // Stable, so equal matches stay in catalogue order.
    hits.sort_by_key(|(score, _)| std::cmp::Reverse(*score));
    hits.into_iter().map(|(_, t)| t).collect()
}

/// `None` if the word doesn't appear at all, so every word has to match something.
fn score(catalog: &Catalog, tool: &Tool, word: &str) -> Option<u32> {
    let category = catalog.categories.iter().find(|c| c.id == tool.category).map_or("", |c| &c.name);
    let mut best = field(&tool.name, word) * 10;
    best = best.max(tool.keywords.iter().map(|k| field(k, word) * 8).max().unwrap_or(0));
    best = best.max(field(category, word) * 3);
    best = best.max(field(&tool.summary, word) * 3);
    for o in &tool.options {
        best = best.max(field(&o.label, word) * 5);
        best = best.max(o.choices.iter().map(|c| field(&c.label, word) * 2).max().unwrap_or(0));
    }
    (best > 0).then_some(best)
}

/// 4 = whole word, 3 = start of a word, 2 = inside a word, 1 = one typo away.
fn field(text: &str, word: &str) -> u32 {
    let text = text.to_lowercase();
    text.split(|c: char| !c.is_alphanumeric())
        .filter(|t| !t.is_empty())
        .map(|t| {
            if t == word { 4 }
            else if t.starts_with(word) { 3 }
            else if word.len() > 2 && t.contains(word) { 2 }
            else if word.len() > 3 && one_typo(t, word) { 1 }
            else { 0 }
        })
        .max()
        .unwrap_or(0)
}

fn one_typo(a: &str, b: &str) -> bool {
    let (a, b): (Vec<char>, Vec<char>) = (a.chars().collect(), b.chars().collect());
    if a.len().abs_diff(b.len()) > 1 {
        return false;
    }
    let start = a.iter().zip(&b).take_while(|(x, y)| x == y).count();
    let end = |i: usize, j: usize| a.get(i..) == b.get(j..);
    end(start + 1, start + 1)
        || end(start + 1, start)
        || end(start, start + 1)
        || (start + 1 < a.len().min(b.len()) && a[start] == b[start + 1] && a[start + 1] == b[start] && end(start + 2, start + 2))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn typos() {
        assert!(one_typo("wallpaper", "walpaper"));
        assert!(one_typo("cursor", "crusor"));
        assert!(one_typo("panel", "panek"));
        assert!(!one_typo("panel", "pencil"));
    }

    #[test]
    fn finds_the_obvious_tool_first() {
        let c = Catalog::get();
        for (query, want) in [("wallpaper", "wallpaper"), ("night light", "night-light"), ("grub", "grub-menu"), ("crusor", "cursor-theme"), ("alt tab", "alt-tab")] {
            let hits = search(c, query);
            assert_eq!(hits.first().map(|t| t.id.as_str()), Some(want), "{query}");
        }
        assert!(search(c, "zzzzqq").is_empty());
    }
}
