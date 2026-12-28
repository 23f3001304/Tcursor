use super::*;
use crate::shoot::browser::Browser;
use crate::shoot::eyes::Blind;
use crate::shoot::page::thing::Sort;
use crate::shoot::run::stage::{Stage, Touch};
use crate::shoot::run::{Player, Watch};
use crate::shoot::steps::never::{self, May};
use crate::shoot::steps::{Act, Site, Step};
use std::io::{Read, Write};
use std::net::TcpListener;
use std::sync::{Arc, Mutex};

const PAGE: &str = include_str!("page_tests.html");

// A site on this computer. Remembers what it was asked for.
fn serve() -> (String, Arc<Mutex<Vec<String>>>) {
    let l = TcpListener::bind("127.0.0.1:0").unwrap();
    let at = format!("http://{}", l.local_addr().unwrap());
    let asked = Arc::new(Mutex::new(Vec::new()));
    let seen = asked.clone();
    std::thread::spawn(move || {
        for s in l.incoming() {
            let (mut s, seen) = (s.unwrap(), seen.clone());
            std::thread::spawn(move || {
                let mut b = [0; 4096];
                let n = s.read(&mut b).unwrap_or(0);
                let head = String::from_utf8_lossy(&b[..n]).into_owned();
                let path = head.split(' ').nth(1).unwrap_or_default().to_string();
                seen.lock().unwrap().push(path);
                let _ = write!(s, "HTTP/1.1 200 OK\r\ncontent-type: text/html; charset=utf-8\r\nconnection: close\r\ncontent-length: {}\r\n\r\n{PAGE}", PAGE.len());
            });
        }
    });
    (at, asked)
}

fn set(at: &str) -> Set {
    let mut set = Set::new(Browser::start(false).unwrap(), false).unwrap();
    set.close_the_door(Site::of(at).unwrap()).unwrap();
    set.open(at).unwrap();
    set
}

fn named(set: &mut Set, name: &str) -> thing::Thing {
    let all = set.things().unwrap();
    let one = all.iter().find(|t| t.name == name && t.sort != Sort::Words);
    one.unwrap_or_else(|| panic!("no {name}: {all:#?}")).clone()
}

// These need a browser, so they are run by hand: `--ignored shoot::page`.
#[test]
#[ignore]
fn time_only_passes_when_we_let_it() {
    let (at, _) = serve();
    let mut s = set(&at);
    let clock = |s: &mut Set| {
        s.ask("[performance.now(), Date.now(), ticks, frames]")
            .unwrap()
    };
    let a = clock(&mut s);
    std::thread::sleep(std::time::Duration::from_millis(300));
    let b = clock(&mut s);
    assert!(
        (b[0].as_f64().unwrap() - a[0].as_f64().unwrap()).abs() < 0.1,
        "{a} {b}"
    );
    for _ in 0..60 {
        s.pass().unwrap();
    }
    let c = clock(&mut s);
    let went = |i: usize| c[i].as_f64().unwrap() - b[i].as_f64().unwrap();
    assert!((went(0) - 1000.0).abs() < 0.1 && (went(1) - 1000.0).abs() < 2.0);
    assert!((went(2) - 10.0).abs() <= 1.0, "a timer of 100 ms");
    assert_eq!(went(3), 60.0, "one picture each");
    let left = "document.getElementById('runs').getBoundingClientRect().left";
    let x = s.ask(left).unwrap().as_f64().unwrap();
    for _ in 0..60 {
        s.pass().unwrap();
    }
    let went = s.ask(left).unwrap().as_f64().unwrap() - x;
    assert!((went - 10.0).abs() < 0.1, "100 points in 10 s: {went}");
}

#[test]
#[ignore]
fn it_stays_on_its_site_and_says_no_to_cookies() {
    let (at, asked) = serve();
    let (far, far_asked) = serve();
    let mut s = set(&at);
    assert_eq!(s.tidied, ["Cookies: Only necessary cookies"]);
    assert_eq!(s.ask("cookies").unwrap(), "no");
    let shown = |s: &mut Set, id: &str| {
        s.ask(&format!(
            "document.getElementById('{id}').checkVisibility()"
        ))
        .unwrap()
    };
    assert_eq!(shown(&mut s, "chat"), false);
    s.ask(&format!("location.href = '{far}/away?secret=1'"))
        .unwrap();
    for _ in 0..30 {
        s.pass().unwrap();
    }
    assert_eq!(s.turned_away(), Some(format!("{far}/away?secret=1")));
    assert!(
        far_asked.lock().unwrap().is_empty(),
        "nothing was sent there"
    );
    assert_eq!(s.ask("location.pathname").unwrap(), "/");
    s.ask("window.open('/second')").unwrap();
    for _ in 0..30 {
        s.pass().unwrap();
    }
    assert_eq!(
        s.ask("location.pathname").unwrap(),
        "/second",
        "in the same page"
    );
    assert!(asked.lock().unwrap().iter().any(|p| p == "/second"));
}

#[test]
#[ignore]
fn the_tree_knows_names_kinds_and_forms() {
    let (at, _) = serve();
    let mut s = set(&at);
    let mail = named(&mut s, "Your address");
    assert_eq!(mail.sort, Sort::Field);
    assert!(
        mail.form.as_ref().unwrap().secret,
        "a password is asked for beside it"
    );
    assert!(never::typing(&mail).is_err());
    assert!(never::typing(&named(&mut s, "Secret word")).is_err());
    let go = named(&mut s, "Go");
    assert!(
        go.sends && never::pressing(&go, May::default()).is_err(),
        "it sends the password off"
    );
    let message = named(&mut s, "Say something");
    assert!(
        never::typing(&message).is_ok() && never::enter(&message, May::default()).is_err(),
        "{message:?}"
    );
    let inner = named(&mut s, "Inside a shadow");
    assert_eq!(inner.sort, Sort::Button);
    assert!(s.reaches(inner.id, inner.middle()).unwrap());
    let covered = named(&mut s, "Covered");
    assert!(!s.reaches(covered.id, covered.middle()).unwrap());
    assert_eq!(s.under(covered.middle()).unwrap().unwrap().name, "On top");
    let all = s.things().unwrap();
    let words: Vec<_> = all.iter().filter(|t| t.name.contains("word")).collect();
    let line = words
        .iter()
        .filter(|t| t.sort == Sort::Words && t.name.starts_with("An"));
    assert_eq!(
        line.map(|t| t.name.as_str()).collect::<Vec<_>>(),
        ["An answer word by word"]
    );
    assert!(!words.iter().any(|t| t.name == "word"), "{words:#?}");
}

#[test]
#[ignore]
fn steps_work_on_a_real_page() {
    let (at, _) = serve();
    let mut s = set(&at);
    let watch = Watch::default();
    let mut blind = Blind;
    let mut p = Player::new(&mut s, &mut blind, &watch, 2.0, None);
    let mut row = Step::new(Act::Click, "Row 40", "");
    row.sees = "Row 40 is open".into();
    let steps = [
        Step::new(Act::Type, "Title", "Käse & more"),
        Step::new(Act::Press, "", "Enter"),
        row,
        Step::new(Act::Scroll, "The end", ""),
    ];
    p.play(&steps).unwrap();
    assert_eq!(p.kept[0].name, "Title");
    assert_eq!(
        s.ask("[document.getElementById('title').value, entered]")
            .unwrap(),
        serde_json::json!(["Käse & more", 1])
    );
    s.touch([5.0, 5.0], Touch::Move).unwrap();
    let e = Player::new(&mut s, &mut blind, &watch, 2.0, None)
        .play(&[Step::new(Act::Click, "Dead button", "")])
        .unwrap_err();
    assert!(e.why.contains("Nothing happens"), "{e:?}");
}
