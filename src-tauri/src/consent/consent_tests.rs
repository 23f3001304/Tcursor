use super::*;

fn desk(name: &str) -> Desk {
    let dir = std::env::temp_dir().join(format!("tcursor-asks-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    Desk::at(dir)
}

fn site(host: &str) -> What {
    What::Site { host: host.into() }
}

const NO_TIME: Duration = Duration::from_millis(1);
const TIME: Duration = Duration::from_secs(20);

// Answers the first question that comes.
fn person(d: &Desk, yes: bool) -> std::thread::JoinHandle<Ask> {
    let d = Desk::at(d.folder.clone());
    std::thread::spawn(move || loop {
        if let Some(a) = d.waiting().pop() {
            d.answer(&a.id, yes).unwrap();
            return a;
        }
        std::thread::sleep(Duration::from_millis(5));
    })
}

#[test]
fn a_yes_counts_for_that_thing_only_and_is_kept() {
    let d = desk("yes");
    let p = person(&d, true);
    d.ask(
        site("rowan.test"),
        "Click \"Start\"",
        TIME,
        &Watch::default(),
    )
    .unwrap();
    assert_eq!(p.join().unwrap().text, "Click \"Start\"");
    d.ask(
        site("rowan.test"),
        "other steps",
        NO_TIME,
        &Watch::default(),
    )
    .unwrap();
    assert!(d
        .ask(site("elsewhere.test"), "", NO_TIME, &Watch::default())
        .is_err());
    let scripts = |project: &str| What::Scripts {
        program: "blender".into(),
        project: project.into(),
    };
    d.grant(scripts("a")).unwrap();
    assert!(d.granted(&scripts("a")) && !d.granted(&scripts("b")));
    std::fs::remove_dir_all(&d.folder).unwrap();
}

#[test]
fn a_no_is_told_and_leaves_nothing_behind() {
    let d = desk("no");
    let p = person(&d, false);
    let e = d
        .ask(site("rowan.test"), "", TIME, &Watch::default())
        .unwrap_err();
    p.join().unwrap();
    assert!(e.contains("said no"), "{e}");
    assert!(d.waiting().is_empty() && !d.granted(&site("rowan.test")));
    std::fs::remove_dir_all(&d.folder).unwrap();
}

#[test]
fn a_question_without_an_answer_stays_open_once() {
    let d = desk("open");
    for _ in 0..2 {
        assert!(d
            .ask(site("rowan.test"), "x", NO_TIME, &Watch::default())
            .unwrap_err()
            .contains("not answered"));
    }
    let all = d.waiting();
    assert_eq!(all.len(), 1);
    let json = serde_json::to_value(&all[0]).unwrap();
    assert_eq!(
        (json["kind"].as_str(), json["host"].as_str()),
        (Some("site"), Some("rowan.test"))
    );
    assert!(d.answer("another", true).is_err());
    let mut old = all[0].clone();
    old.at_ms -= OLD_MS + 1;
    std::fs::write(d.question(&old.id), serde_json::to_vec(&old).unwrap()).unwrap();
    assert!(d.waiting().is_empty() && d.answer(&old.id, true).is_err());
    std::fs::remove_dir_all(&d.folder).unwrap();
}
