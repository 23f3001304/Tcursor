const ONES: [&str; 20] = [
    "zero",
    "one",
    "two",
    "three",
    "four",
    "five",
    "six",
    "seven",
    "eight",
    "nine",
    "ten",
    "eleven",
    "twelve",
    "thirteen",
    "fourteen",
    "fifteen",
    "sixteen",
    "seventeen",
    "eighteen",
    "nineteen",
];
const TENS: [&str; 10] = [
    "", "", "twenty", "thirty", "forty", "fifty", "sixty", "seventy", "eighty", "ninety",
];
const LARGE: [(u64, &str); 4] = [
    (1_000_000_000, "billion"),
    (1_000_000, "million"),
    (1_000, "thousand"),
    (100, "hundred"),
];
const MONEY: [(char, &str, &str); 3] = [
    ('$', "dollar", "dollars"),
    ('\u{20ac}', "euro", "euros"),
    ('\u{a3}', "pound", "pounds"),
];

fn small(n: u64) -> String {
    match (n / 10, n % 10) {
        (0 | 1, _) => ONES[n as usize].into(),
        (tens, 0) => TENS[tens as usize].into(),
        (tens, one) => format!("{}-{}", TENS[tens as usize], ONES[one as usize]),
    }
}

fn whole(n: u64) -> String {
    let Some((of, name)) = LARGE.into_iter().find(|(of, _)| n >= *of) else {
        return small(n);
    };
    let head = format!("{} {name}", whole(n / of));
    match n % of {
        0 => head,
        rest => format!("{head} {}", whole(rest)),
    }
}

// "nineteen eighty-four", "two thousand five", "twenty twenty-six".
fn year(n: u64) -> String {
    match (n / 100, n % 100) {
        (20, 0..=9) => whole(n),
        (century, 0) => format!("{} hundred", small(century)),
        (century, rest @ 1..=9) => format!("{} oh {}", small(century), small(rest)),
        (century, rest) => format!("{} {}", small(century), small(rest)),
    }
}

fn digits(text: &str) -> String {
    let own = text.chars().filter_map(|c| c.to_digit(10));
    own.map(|d| ONES[d as usize]).collect::<Vec<_>>().join(" ")
}

// A number as it is written: "38,000", "3.5", "2026" or "007".
fn number(text: &str) -> Option<String> {
    let (head, tail) = text.split_once('.').unwrap_or((text, ""));
    let plain: String = head.chars().filter(|c| *c != ',').collect();
    let only = |t: &str| t.chars().all(|c| c.is_ascii_digit());
    if plain.is_empty() || !only(&plain) || !only(tail) || (tail.is_empty() && text.contains('.')) {
        return None;
    }
    let n: u64 = plain.parse().ok().filter(|n| *n < 1_000_000_000_000)?;
    let own = match n {
        _ if plain.len() > 1 && plain.starts_with('0') => digits(&plain),
        1100..=2099 if plain.len() == head.len() && tail.is_empty() => year(n),
        _ => whole(n),
    };
    Some(match tail {
        "" => own,
        _ => format!("{own} point {}", digits(tail)),
    })
}

// "third" of "three", and "ninety-first" of "ninety-one".
fn nth(own: &str) -> String {
    const ODD: [(&str, &str); 7] = [
        ("one", "first"),
        ("two", "second"),
        ("three", "third"),
        ("five", "fifth"),
        ("eight", "eighth"),
        ("nine", "ninth"),
        ("twelve", "twelfth"),
    ];
    let odd = ODD
        .into_iter()
        .find_map(|(n, to)| own.strip_suffix(n).map(|head| format!("{head}{to}")));
    odd.unwrap_or_else(|| match own.strip_suffix('y') {
        Some(head) => format!("{head}ieth"),
        None => format!("{own}th"),
    })
}

fn many(own: &str) -> String {
    match own.strip_suffix('y') {
        Some(head) => format!("{head}ies"),
        None => format!("{own}s"),
    }
}

// Several numbers in a row, as in "16:9", "2-3" and "1.2.3".
fn row(text: &str) -> Option<String> {
    let dots = text.matches('.').count() > 1;
    let (apart, with): (&[char], _) = match dots {
        true => (&['.'], " point "),
        false => (&[':', '-', '/'], " "),
    };
    let all: Option<Vec<String>> = text.split(apart).map(number).collect();
    all.map(|all| all.join(with))
}

fn word(text: &str) -> String {
    if text == "&" {
        return "and".into();
    }
    let digit = |c: char| c.is_ascii_digit();
    let (Some(from), Some(to)) = (text.find(digit), text.rfind(digit)) else {
        return text.into();
    };
    let (before, after) = (&text[..from], &text[to + 1..]);
    let Some(own) = row(&text[from..=to]) else {
        return text.into();
    };
    if let Some(rest) = after.strip_prefix('%') {
        return format!("{before}{own} percent{rest}");
    }
    if let Some((sign, one, more)) = MONEY.iter().find(|m| before.ends_with(m.0)) {
        let name = if own == "one" { one } else { more };
        return format!("{}{own} {name}{after}", before.trim_end_matches(*sign));
    }
    let ends = after.find(|c: char| !c.is_alphanumeric());
    let (tail, rest) = after.split_at(ends.unwrap_or(after.len()));
    // A name such as "B2B" or "4K" is said piece by piece.
    let head = match before.ends_with(char::is_alphanumeric) {
        true => format!("{before} "),
        false => before.into(),
    };
    match tail {
        "" => format!("{head}{own}{rest}"),
        "st" | "nd" | "rd" | "th" => format!("{head}{}{rest}", nth(&own)),
        "s" => format!("{head}{}{rest}", many(&own)),
        _ => format!("{head}{own} {tail}{rest}"),
    }
}

// An English sentence with its numbers in words, for a voice that only knows words.
pub fn in_words(sentence: &str) -> String {
    let all: Vec<String> = sentence.split(' ').map(word).collect();
    all.join(" ")
}

#[cfg(test)]
#[path = "numbers_tests.rs"]
mod tests;
