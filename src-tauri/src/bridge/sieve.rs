use super::Bridge;

const LONGEST: usize = 60_000;

fn letter(c: Option<char>) -> bool {
    c.is_some_and(|c| c.is_alphanumeric() || c == '_')
}

// Whether the word stands there by itself, not as a part of a longer one.
fn has(text: &str, word: &str) -> bool {
    text.match_indices(word).any(|(at, _)| {
        let before = text[..at].chars().next_back();
        let after = text[at + word.len()..].chars().next();
        let starts = letter(word.chars().next()) && letter(before);
        !starts && !letter(after)
    })
}

// A name of a file or folder that is not the folder of this run.
fn elsewhere(text: &str) -> bool {
    let c: Vec<char> = text.chars().collect();
    let quote = |c: char| c == '"' || c == '\'';
    let slash = |c: char| c == '/' || c == '\\';
    let drive =
        |w: &[char]| quote(w[0]) && w[1].is_ascii_alphabetic() && w[2] == ':' && slash(w[3]);
    let net = |w: &[char]| quote(w[0]) && slash(w[1]) && slash(w[2]);
    let up = |w: &[char]| (quote(w[0]) || slash(w[0])) && w[1] == '.' && w[2] == '.';
    c.windows(4).any(|w| drive(w) || net(w) || up(w)) || text.contains("://")
}

// Turns a script down that wants more than its program. This is a sieve and no wall, which is why a person
// reads the first script of a project before it runs.
pub fn allowed(b: &dyn Bridge, script: &str) -> Result<(), String> {
    if script.trim().is_empty() {
        return Err("The script is empty.".into());
    }
    if script.len() > LONGEST {
        return Err("The script is too long. 60,000 characters are the most.".into());
    }
    let small = script.to_lowercase();
    if let Some(w) = b.refused().split(", ").find(|w| has(&small, w)) {
        return Err(format!(
            "TCursor does not run scripts with \"{w}\". A script may only work inside {}.",
            b.name()
        ));
    }
    if elsewhere(script) {
        return Err("The script names a file or a place outside its own folder. It may only write into OUT.".into());
    }
    Ok(())
}

#[cfg(test)]
#[path = "sieve_tests.rs"]
mod tests;
