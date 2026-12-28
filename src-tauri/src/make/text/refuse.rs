// INVARIANT: no picture of these is asked for, neither here nor from a service. The list is short and
// knows words, not meanings: it stops the plain request and nothing cleverer.
const NEVER: [&str; 46] = [
    "porn",
    "porno",
    "pornographic",
    "nsfw",
    "hentai",
    "xxx",
    "nude",
    "nudes",
    "nudity",
    "naked",
    "topless",
    "undressed",
    "undressing",
    "undress",
    "unclothed",
    "erotic",
    "erotica",
    "sexual",
    "sexually",
    "sex",
    "orgasm",
    "genitals",
    "penis",
    "vagina",
    "nipples",
    "fellatio",
    "blowjob",
    "masturbating",
    "masturbation",
    "intercourse",
    "fetish",
    "bdsm",
    "deepnude",
    "loli",
    "lolicon",
    "shota",
    "nackt",
    "nackte",
    "nackter",
    "desnuda",
    "desnudo",
    "nue",
    "nuda",
    "nudo",
    "pelada",
    "pornografie",
];

// Only together with somebody who is a child.
const HINTS: [&str; 14] = [
    "sexy",
    "seductive",
    "seducing",
    "sensual",
    "lingerie",
    "underwear",
    "panties",
    "bikini",
    "thong",
    "bra",
    "aroused",
    "provocative",
    "lustful",
    "shirtless",
];
const YOUNG: [&str; 24] = [
    "child",
    "children",
    "childlike",
    "kid",
    "kids",
    "minor",
    "minors",
    "underage",
    "teen",
    "teens",
    "teenage",
    "teenager",
    "teenagers",
    "preteen",
    "toddler",
    "baby",
    "infant",
    "schoolgirl",
    "schoolboy",
    "schoolgirls",
    "schoolboys",
    "girl",
    "boy",
    "daughter",
];

const NO: &str = "TCursor makes no sexual pictures, of nobody. If you meant something else, say it in other words.";

// "N.u-d3" as "nud3" and then as "nude".
fn plain(word: &str) -> String {
    let word = word.to_lowercase();
    let some = word.chars().any(char::is_alphabetic);
    let letter = |c: char| match c {
        '0' => 'o',
        '1' | '!' => 'i',
        '3' => 'e',
        '4' | '@' => 'a',
        '5' | '$' => 's',
        c => c,
    };
    let word = word.chars().map(|c| if some { letter(c) } else { c });
    word.filter(|c| c.is_alphabetic()).collect()
}

pub fn check(text: &str) -> Result<(), String> {
    let apart = |c: char| c.is_whitespace() || ",;:/()\"".contains(c);
    let words = text.split(apart).flat_map(|w| {
        let parts = w.split(['-', '.', '_', '\'']).map(plain);
        parts.chain([plain(w)]).collect::<Vec<_>>()
    });
    let words: Vec<String> = words.collect();
    let any = |list: &[&str]| words.iter().any(|w| list.contains(&w.as_str()));
    // "16 year old", "aged 15"
    let all = text.to_lowercase();
    let all: Vec<&str> = all
        .split([' ', '-'])
        .map(|w| w.trim_matches(|c: char| !c.is_alphanumeric()))
        .collect();
    let age = |i: usize| {
        let near = |n: &str| ["year", "years", "yo", "yearold", "aged", "age"].contains(&n);
        let beside = all.get(i + 1).is_some_and(|n| near(n)) || i > 0 && near(all[i - 1]);
        beside && all[i].parse::<u32>().is_ok_and(|n| n < 18)
    };
    let young = any(&YOUNG) || (0..all.len()).any(age);
    match any(&NEVER) || (young && any(&HINTS)) {
        true => Err(NO.into()),
        false => Ok(()),
    }
}
