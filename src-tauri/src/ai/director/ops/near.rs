// Names close to one that does not exist, best first.
pub fn near<'a>(word: &str, all: impl Iterator<Item = &'a str>) -> Vec<&'a str> {
    let word = word.to_lowercase().replace([' ', '_'], "-");
    let parts: Vec<&str> = word.split('-').filter(|p| p.len() > 2).collect();
    let mut found: Vec<(usize, &str)> = all
        .filter_map(|k| {
            let shared = parts.iter().filter(|p| k.contains(**p)).count();
            let same_start = k
                .chars()
                .zip(word.chars())
                .take_while(|(a, b)| a == b)
                .count();
            (shared > 0 || same_start > 2).then_some((shared * 10 + same_start, k))
        })
        .collect();
    found.sort_by_key(|f| std::cmp::Reverse(f.0));
    found.into_iter().take(3).map(|f| f.1).collect()
}

pub fn or_near<'a>(word: &str, all: impl Iterator<Item = &'a str>) -> String {
    match near(word, all) {
        v if v.is_empty() => String::new(),
        v => format!(" Did you mean {}?", v.join(" or ")),
    }
}
