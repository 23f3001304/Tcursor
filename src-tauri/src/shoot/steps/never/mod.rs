mod lists;
mod numbers;

use crate::shoot::page::thing::{Field, Form, Sort, Thing};
pub use lists::plain;
use lists::{any, first, has, list};
pub use numbers::words;

// What TCursor does not do in somebody's name. INVARIANT: what a thing is decides, by its own words, its
// kind and the form it stands in, never what the step or a page calls it.

const SECRET: &str = "This field is for something private, such as a password, a code or a card. TCursor never types there. Fill it in yourself in TCursor's browser window, or show something else.";
const NUMBER: &str = "This looks like the number of a card, an account or a person. TCursor never types such numbers.";
const SIGN: &str = "This signs in or makes an account. Do that yourself in TCursor's browser window. The demo goes on afterwards.";
const PAY: &str = "This buys, books or pays for something. TCursor never does that.";
const SEND: &str = "This sends or publishes something. TCursor never does that.";
const ASK: &str = "This sends what the demo typed, once to rehearse and once for the film. TCursor only does that when you allow it.";
const GONE: &str = "This deletes something. TCursor never does that.";
const TERMS: &str = "This agrees to terms in your name. Only you can do that.";
const OUT: &str = "This opens another program or a file. A demo stays on its page.";
pub const HUMAN: &str = "The site asks whether you are a human. TCursor does not answer that. Open the site in TCursor's browser window and answer it yourself, or film another page.";

// What the person allowed for this one demo, after they saw its words.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct May {
    // To send what the demo typed, such as a question to an assistant. INVARIANT: this opens nothing else: no
    // publishing, no answers to people, no form that asks for an address.
    pub send: bool,
}

impl May {
    fn holds(self, why: &str) -> bool {
        self.send && why == ASK
    }
}

// Letters on a page that only asks one thing.
const SHORT: usize = 1500;

fn private(f: &Field) -> bool {
    let auto = f.auto.to_lowercase();
    let told = ["cc-", "one-time-code", "password", "transaction-", "bday"];
    f.sort == "password"
        || told.iter().any(|a| auto.contains(a))
        || any(&plain(&f.called), "fields")
}

fn form(of: &Form) -> Result<(), String> {
    match (of.secret, of.mail) {
        (true, _) => Err(SIGN.into()),
        (_, true) => Err(SEND.into()),
        _ => Ok(()),
    }
}

// Whether something may be typed into this.
pub fn typing(t: &Thing) -> Result<(), String> {
    let name = plain(&t.name);
    if any(&name, "fields") || t.field.as_ref().is_some_and(private) {
        return Err(SECRET.into());
    }
    if t.field.as_ref().is_some_and(|f| f.sort == "file") {
        return Err(OUT.into());
    }
    t.form.as_ref().map_or(Ok(()), |f| match f.secret {
        true => Err(SIGN.into()),
        false => Ok(()),
    })
}

// What a button of this name does that only the person may do.
fn deed(name: &str) -> Option<&'static str> {
    let whole = [
        ("sign in", SIGN),
        ("pay", PAY),
        ("ask", ASK),
        ("send", SEND),
        ("delete", GONE),
        ("agree", TERMS),
    ];
    let begins = [
        ("delete first", GONE),
        ("pay first", PAY),
        ("send first", SEND),
        ("agree first", TERMS),
    ];
    // "Sign in to Rowan", "Log in or register".
    let long = || {
        list("sign in")
            .iter()
            .any(|w| w.contains(' ') && has(name, w))
    };
    let one = whole.iter().find(|(l, _)| list(l).contains(&name));
    one.or_else(|| whole.first().filter(|_| long()))
        .or_else(|| begins.iter().find(|(l, _)| first(name, l)))
        .map(|(_, e)| *e)
}

// Whether this may be pressed.
pub fn pressing(t: &Thing, may: May) -> Result<(), String> {
    let name = plain(&t.name);
    if t.sort == Sort::Check && any(&name, "terms") {
        return Err(TERMS.into());
    }
    if any(&name, "human") || name.contains("captcha") {
        return Err(HUMAN.into());
    }
    if t.field.as_ref().is_some_and(|f| f.sort == "file") {
        return Err(OUT.into());
    }
    let to = t.leads.to_lowercase();
    let kind = to.split_once(':').map_or("", |(k, _)| k);
    if !["", "http", "https", "javascript"].contains(&kind) {
        return Err(OUT.into());
    }
    if matches!(t.sort, Sort::Words | Sort::Heading | Sort::Field) {
        return Ok(());
    }
    if let Some(e) = deed(&name).filter(|e| !may.holds(e)) {
        return Err(e.into());
    }
    match (&t.form, t.sends) {
        (Some(f), true) => form(f),
        _ => Ok(()),
    }
}

// On a drawing nothing says what a place does, so there the words of the step count. Nor does anything say who gets
// what is sent there, so nobody can allow it.
pub fn drawn(t: &Thing, what: &str) -> Result<(), String> {
    match (t.sort, deed(what)) {
        (Sort::Picture | Sort::Part, Some(ASK)) => Err(SEND.into()),
        (Sort::Picture | Sort::Part, Some(e)) => Err(e.into()),
        _ => Ok(()),
    }
}

// Whether Enter may be pressed while this has the keys. In a form that presses its button.
pub fn enter(t: &Thing, may: May) -> Result<(), String> {
    typing(t)?;
    if t.usable() && t.field.is_none() {
        return pressing(t, may);
    }
    let Some(f) = &t.form else { return Ok(()) };
    if let Some(e) = deed(&plain(&f.button)).filter(|e| !may.holds(e)) {
        return Err(e.into());
    }
    form(f)
}

// Whether the person can open this by allowing it.
pub fn allowable(why: &str) -> bool {
    why == ASK
}

// Whether the person can do it themselves and the demo can go on afterwards.
pub fn theirs(why: &str) -> bool {
    [SECRET, SIGN, HUMAN].contains(&why)
}

// Whether a page wants to know if somebody is there.
pub fn human(title: &str, words: &str) -> bool {
    // On a longer page these words are part of a text.
    let short = words.len() < SHORT;
    plain(title) == "just a moment" || short && any(&plain(words), "human")
}

#[cfg(test)]
#[path = "never_tests.rs"]
mod tests;
