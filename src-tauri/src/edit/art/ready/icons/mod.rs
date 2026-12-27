use flate2::read::GzDecoder;
use std::collections::BTreeMap;
use std::io::Read;
use std::sync::OnceLock;

// The Tabler icons, each drawn in a square of 24 units. A name that ends in "-filled" is a solid one.
fn icons() -> &'static BTreeMap<&'static str, &'static str> {
    static I: OnceLock<BTreeMap<&str, &str>> = OnceLock::new();
    I.get_or_init(|| {
        let mut all = String::new();
        let mut packed = GzDecoder::new(&include_bytes!("icons.gz")[..]);
        packed
            .read_to_string(&mut all)
            .expect("the bundled icons are whole");
        let all: &'static str = Box::leak(all.into_boxed_str());
        all.lines().filter_map(|l| l.split_once('\t')).collect()
    })
}

pub fn icon(name: &str) -> Option<impl Iterator<Item = &'static str>> {
    icons().get(name).map(|d| d.split('|'))
}

pub fn filled(name: &str) -> bool {
    name.ends_with("-filled")
}

// Names in which every one of these words occurs, those that begin with the first one before the others.
pub fn find(words: &str, most: usize) -> Vec<&'static str> {
    let words: Vec<String> = words
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty())
        .map(str::to_lowercase)
        .collect();
    let Some(first) = words.first() else {
        return Vec::new();
    };
    let has = |name: &&&str| words.iter().all(|w| name.contains(w.as_str()));
    let mut found: Vec<&str> = icons().keys().filter(has).copied().collect();
    found.sort_by_key(|n| (*n != first, !n.starts_with(first.as_str()), n.len(), *n));
    found.truncate(most);
    found
}
