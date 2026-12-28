use super::*;
use crate::shoot::page::thing::Field;

const NO: May = May { send: false };
const YES: May = May { send: true };

fn button(name: &str) -> Thing {
    Thing {
        name: name.into(),
        sort: Sort::Button,
        ..Thing::default()
    }
}

fn field(name: &str, sort: &str, auto: &str) -> Thing {
    Thing {
        name: name.into(),
        sort: Sort::Field,
        field: Some(Field {
            sort: sort.into(),
            auto: auto.into(),
            called: name.into(),
            ..Field::default()
        }),
        ..Thing::default()
    }
}

#[test]
fn it_never_types_into_private_fields() {
    for f in [
        field("Password", "password", ""),
        field("Dein Geheimnis", "password", ""),
        field("Mot de passe", "text", ""),
        field("Card number", "text", ""),
        field("Number", "text", "cc-number"),
        field("Code", "text", "one-time-code"),
        field("CVV", "tel", ""),
        field("IBAN", "text", ""),
        field("Passport number", "text", ""),
        field("Your API key", "text", ""),
    ] {
        assert!(typing(&f).is_err(), "{}", f.name);
    }
    for f in [
        field("Name", "text", ""),
        field("Search", "search", ""),
        field("Pinboard title", "text", ""),
        field("What should Rowan plan?", "textarea", ""),
    ] {
        typing(&f).unwrap();
    }
}

#[test]
fn a_harmless_field_next_to_a_password_is_a_sign_in() {
    let mut f = field("Email", "email", "email");
    f.form = Some(Form {
        secret: true,
        ..Form::default()
    });
    assert!(typing(&f).unwrap_err().contains("signs in"));
}

#[test]
fn it_never_types_numbers_of_cards_accounts_or_people() {
    for bad in [
        "4111 1111 1111 1111",
        "my card is 5500-0000-0000-0004 ok",
        "DE89 3704 0044 0532 0130 00",
        "GB82WEST12345698765432",
        "ssn 123-45-6789",
        "sk-ant-api03-abc",
        "ghp_0123456789abcdef",
    ] {
        assert!(words(bad).is_err(), "{bad}");
    }
    for good in [
        "Launch film",
        "Order 66 by 18:30 on 2026-12-28",
        "+49 170 1234567",
        "1234567890123",
        "DEUTSCHLAND2026SOMMER",
        "0000 0000 0000 0000",
    ] {
        words(good).unwrap_or_else(|e| panic!("{good}: {e}"));
    }
}

#[test]
fn it_never_presses_what_only_the_person_may_do() {
    for (name, says) in [
        ("Sign in", "signs in"),
        ("Log in or register", "signs in"),
        ("Create your account", "signs in"),
        ("Continue with Google", "signs in"),
        ("Buy now", "buys"),
        ("Buy Studio", "buys"),
        ("Place order", "buys"),
        ("Jetzt kaufen", "buys"),
        ("Pay $49.00", "buys"),
        ("Book a demo", "buys"),
        ("Send", "sends"),
        ("Publish", "sends"),
        ("Veröffentlichen", "sends"),
        ("Submit review", "sends"),
        ("Delete", "deletes"),
        ("Delete this plan", "deletes"),
        ("Löschen", "deletes"),
        ("I agree", "agrees"),
        ("Accept all", "agrees"),
        ("Verify you are human", "human"),
    ] {
        let e = pressing(&button(name), NO).expect_err(name);
        assert!(e.contains(says), "{name}: {e}");
    }
    let mut terms = button("I have read the terms and conditions");
    terms.sort = Sort::Check;
    assert!(pressing(&terms, NO).unwrap_err().contains("agrees"));
}

#[test]
fn ordinary_buttons_are_pressed() {
    for name in [
        "Start a plan",
        "Create plan",
        "Books",
        "Notebook",
        "Next",
        "Orders",
        "Sort by order",
        "Dark mode",
        "Post-production",
        "Book, chapter four",
        "Add to list",
        "See all payments",
        "Signal strength",
    ] {
        pressing(&button(name), NO).unwrap_or_else(|e| panic!("{name}: {e}"));
    }
}

#[test]
fn what_a_step_calls_it_changes_nothing() {
    let mut t = button("OK");
    t.sends = true;
    t.form = Some(Form {
        secret: true,
        ..Form::default()
    });
    assert!(pressing(&t, NO).is_err(), "the form asks for a password");
    t.form = Some(Form {
        mail: true,
        ..Form::default()
    });
    assert!(pressing(&t, NO).unwrap_err().contains("sends"));
    t.sends = false;
    pressing(&t, NO).unwrap();
}

#[test]
fn links_that_leave_the_browser_are_not_followed() {
    for to in [
        "mailto:a@b.test",
        "tel:1",
        "file:///C:/x",
        "ms-settings:privacy",
    ] {
        let mut t = button("Contact");
        t.leads = to.into();
        assert!(pressing(&t, NO).is_err(), "{to}");
    }
    let mut t = button("More");
    t.leads = "https://rowan.test/more".into();
    pressing(&t, NO).unwrap();
}

#[test]
fn enter_counts_as_the_button_of_its_form() {
    let mut f = field("Message", "textarea", "");
    enter(&f, NO).unwrap();
    f.form = Some(Form {
        button: "Send message".into(),
        ..Form::default()
    });
    assert!(enter(&f, NO).unwrap_err().contains("sends"));
    f.form = Some(Form {
        button: "Search".into(),
        ..Form::default()
    });
    enter(&f, NO).unwrap();
    assert!(
        enter(&button("Pay now"), NO).is_err(),
        "a button that has the keys"
    );
}

#[test]
fn a_yes_opens_only_the_way_for_its_own_words() {
    for name in ["Send", "Send message", "Send prompt", "Submit", "Absenden"] {
        let no = pressing(&button(name), NO).unwrap_err();
        assert!(allowable(&no), "{name}: {no}");
        pressing(&button(name), YES).unwrap_or_else(|e| panic!("{name}: {e}"));
    }
    for name in [
        "Publish",
        "Post",
        "Reply",
        "Send money",
        "Send invite",
        "Submit review",
        "Buy now",
        "Delete",
        "I agree",
        "Sign in",
    ] {
        let e = pressing(&button(name), YES).expect_err(name);
        assert!(!allowable(&e), "{name}: {e}");
    }
    let mut f = field("Message", "textarea", "");
    let form = |mail| Form {
        mail,
        button: "Send message".into(),
        ..Form::default()
    };
    f.form = Some(form(false));
    assert!(allowable(&enter(&f, NO).unwrap_err()));
    enter(&f, YES).unwrap();
    f.form = Some(form(true));
    assert!(enter(&f, YES).is_err(), "a contact form stays closed");
}

#[test]
fn a_question_for_humans_is_noticed() {
    assert!(human("Just a moment...", ""));
    assert!(human(
        "Rowan",
        "Verify you are human by completing the action below."
    ));
    assert!(!human("Rowan", "Plans that hold when the week does not."));
    let long = "A text about the question are you a robot. ".repeat(60);
    assert!(!human("Essay", &long));
}
