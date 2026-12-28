use super::{NUMBER, SECRET};

// How keys of services begin.
const KEYS: [&str; 7] = [
    "sk-",
    "ghp_",
    "github_pat_",
    "xoxb-",
    "AKIA",
    "AIza",
    "-----BEGIN",
];

fn luhn(digits: &[u32]) -> bool {
    let sum: u32 = digits
        .iter()
        .rev()
        .enumerate()
        .map(|(i, d)| {
            if i % 2 == 0 {
                *d
            } else {
                d * 2 / 10 + d * 2 % 10
            }
        })
        .sum();
    (13..=19).contains(&digits.len()) && sum % 10 == 0 && digits.iter().any(|d| *d > 0)
}

fn iban(word: &str) -> bool {
    let c: Vec<char> = word.to_uppercase().chars().collect();
    if !(15..=34).contains(&c.len())
        || !c[..2].iter().all(char::is_ascii_uppercase)
        || !c[2..4].iter().all(char::is_ascii_digit)
        || !c.iter().all(char::is_ascii_alphanumeric)
    {
        return false;
    }
    let turned = c[4..].iter().chain(&c[..4]);
    let left = turned.fold(0u32, |n, c| match c.to_digit(36) {
        Some(v) if v > 9 => (n * 100 + v) % 97,
        Some(v) => (n * 10 + v) % 97,
        None => n,
    });
    left == 1
}

// Runs of digits, with the spaces and lines people put into long numbers.
fn numbers(text: &str) -> Vec<Vec<u32>> {
    let mut out = vec![Vec::new()];
    for c in text.chars() {
        match c.to_digit(10) {
            Some(d) => out.last_mut().unwrap().push(d),
            None if c == ' ' || c == '-' => {}
            None => out.push(Vec::new()),
        }
    }
    out
}

fn person(word: &str) -> bool {
    let parts: Vec<&str> = word.split('-').collect();
    let long =
        |i: usize, n: usize| parts[i].len() == n && parts[i].bytes().all(|b| b.is_ascii_digit());
    parts.len() == 3 && long(0, 3) && long(1, 2) && long(2, 4)
}

// Text that is never typed, wherever it should go.
pub fn words(text: &str) -> Result<(), String> {
    let joined: String = text.split_whitespace().collect();
    let bad = numbers(text).iter().any(|n| luhn(n))
        || iban(&joined)
        || text.split_whitespace().any(|w| iban(w) || person(w));
    if bad {
        return Err(NUMBER.into());
    }
    match text
        .split_whitespace()
        .any(|w| KEYS.iter().any(|k| w.starts_with(k)))
    {
        true => Err(SECRET.into()),
        false => Ok(()),
    }
}
