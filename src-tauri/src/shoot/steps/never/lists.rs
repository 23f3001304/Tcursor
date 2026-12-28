use std::collections::HashMap;
use std::sync::OnceLock;

// INVARIANT: written the way `plain` gives names, in small letters without accents.
const WORDS: &str = include_str!("words.txt");

pub fn list(name: &str) -> &'static [&'static str] {
    static ALL: OnceLock<HashMap<&str, Vec<&str>>> = OnceLock::new();
    let all = ALL.get_or_init(|| {
        let parts = WORDS.split('[').filter_map(|p| p.split_once(']'));
        let words = |t: &'static str| t.split(',').map(str::trim).filter(|w| !w.is_empty());

        parts.map(|(name, t)| (name, words(t).collect())).collect()
    });
    all.get(name).map_or(&[], Vec::as_slice)
}

// Small letters and digits, one space between words, no accents.
pub fn plain(text: &str) -> String {
    let mut out = String::new();
    for c in text.chars().flat_map(char::to_lowercase) {
        let c = match c {
            'ä' | 'á' | 'à' | 'â' | 'ã' => 'a',
            'ö' | 'ó' | 'ò' | 'ô' | 'õ' => 'o',
            'ü' | 'ú' | 'ù' | 'û' => 'u',
            'é' | 'è' | 'ê' | 'ë' => 'e',
            'í' | 'ì' | 'î' => 'i',
            'ñ' => 'n',
            'ç' => 'c',
            c => c,
        };
        if c.is_alphanumeric() {
            out.push(c);
        } else if !out.ends_with(' ') && !out.is_empty() {
            out.push(' ');
        }
    }
    out.trim_end().to_string()
}

// Whether these words stand in the text, as whole words.
pub fn has(text: &str, words: &str) -> bool {
    format!(" {text} ").contains(&format!(" {words} "))
}

pub fn any(text: &str, name: &str) -> bool {
    list(name).iter().any(|w| has(text, w))
}

// Whether the text begins with one of these.
pub fn first(text: &str, name: &str) -> bool {
    let long = format!("{text} ");
    list(name)
        .iter()
        .any(|w| long.starts_with(&format!("{w} ")))
}
