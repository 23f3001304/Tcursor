use super::{library, Entry, Sort};
use std::sync::OnceLock;

// Words that stand in every question and say nothing about what is looked for.
const EMPTY: &str = "a about all an and any are as at be been by can chart could did diagram do does for from \
    get give graphic had has have how i if in into is it its like make me my need no not of on or our out picture \
    please really show shows so some something tell than that the their them there they thing things this to us \
    use very want was way we were what when where which who why will with would you your";
// What a hit is worth in the name, in the words to search for, in what it is for, and in its family.
const WORTH: [f32; 4] = [3.0, 2.0, 1.0, 1.0];
// Two words mean the same when so much of the shorter one, but at least so many letters, is the same.
const SAME: f32 = 0.75;
const LEAST: usize = 4;

struct Told {
    entry: &'static Entry,
    fields: [Vec<String>; 4],
}

fn words(text: &str) -> Vec<String> {
    let all = text.split(|c: char| !c.is_alphanumeric());
    let all = all.map(str::to_lowercase).filter(|w| !w.is_empty());
    all.map(|w| stem(&w)).collect()
}

fn stem(w: &str) -> String {
    if let Some(b) = w.strip_suffix("ies").filter(|b| b.len() >= 3) {
        return format!("{b}y");
    }
    let ends = ["ing", "ed", "es", "s"];
    let bare = ends.iter().find_map(|e| w.strip_suffix(e));
    bare.filter(|b| b.len() >= 3).unwrap_or(w).to_string()
}

fn alike(a: &str, b: &str) -> bool {
    if a == b {
        return true;
    }
    let same = a.bytes().zip(b.bytes()).take_while(|(a, b)| a == b).count();
    same >= LEAST && same as f32 >= SAME * a.len().max(b.len()) as f32
}

fn told() -> &'static [Told] {
    static ALL: OnceLock<Vec<Told>> = OnceLock::new();
    ALL.get_or_init(|| {
        let one = |entry: &'static Entry| {
            let name = format!("{} {}", entry.key, entry.name);
            let fields = [&name, &entry.words, &entry.good, &entry.family].map(|t| words(t));
            Told { entry, fields }
        };
        library().iter().map(one).collect()
    })
}

// How well one word fits an entry: the best place in which it stands.
fn worth(t: &Told, word: &str) -> f32 {
    let has = |all: &Vec<String>| all.iter().any(|w| alike(w, word));
    let there = t.fields.iter().zip(WORTH).filter(|(all, _)| has(all));
    there.map(|(_, w)| w).fold(0.0, f32::max)
}

// The entries that fit a question best. A word that few entries have counts for more than one that many have.
pub fn find(question: &str, sort: Option<Sort>, most: usize) -> Vec<&'static Entry> {
    let empty: Vec<String> = words(EMPTY);
    let mut asked = words(question);
    asked.retain(|w| !empty.contains(w));
    asked.dedup();
    let all: Vec<&Told> = told()
        .iter()
        .filter(|t| sort.is_none_or(|s| t.entry.kind == s))
        .collect();
    let mut found: Vec<(f32, &Entry)> = all.iter().map(|t| (0.0, t.entry)).collect();
    for word in &asked {
        let hits: Vec<f32> = all.iter().map(|t| worth(t, word)).collect();
        let many = hits.iter().filter(|h| **h > 0.0).count();
        let rare = (all.len() as f32 / many.max(1) as f32).ln() + 0.5;
        found
            .iter_mut()
            .zip(hits)
            .for_each(|(f, h)| f.0 += h * rare);
    }
    found.retain(|f| f.0 > 0.0);
    found.sort_by(|a, b| b.0.total_cmp(&a.0));
    found.into_iter().take(most).map(|f| f.1).collect()
}
