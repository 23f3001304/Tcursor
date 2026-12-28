use super::{busy, make, ONE};
use crate::make::clean::Pixels;
use crate::make::fake::{ball, Place};
use crate::make::packs::{MODELS, PICTURES};
use crate::make::setup::{Change, Models};
use crate::make::watch::{Now, Watch, RECORDING, STOPPED};
use crate::make::{Ask, Kind, What};
use crate::ports::secrets::fake::FakeSecrets;
use crate::session::record::keep::claim::Claim;
use crate::shelf::{self, Asset};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

fn ask(say: &str, kind: Kind, seed: u32) -> Ask {
    Ask {
        say: say.into(),
        kind,
        seed: Some(seed),
        size: [320, 256],
        ..Ask::default()
    }
}

fn made(p: &Place, ask: Ask) -> Result<Asset, String> {
    make(&p.0, &FakeSecrets::default(), ask, &Watch::default())
}

fn file(p: &Place, a: &Asset, name: &str) -> Vec<u8> {
    std::fs::read(p.0.shelf.join(&a.id).join(name)).unwrap()
}

// What the fake painter was told: the words, and its options.
fn asked(seed: u32) -> String {
    let file = std::env::temp_dir().join(format!("tcursor-asked-{seed}.txt"));
    let text = std::fs::read_to_string(&file).unwrap();
    let _ = std::fs::remove_file(file);
    text
}

#[test]
fn an_object_is_painted_cut_out_marked_and_put_on_the_shelf() {
    let p = Place::new("object").with(&PICTURES);
    let told: Arc<Mutex<Vec<Now>>> = Arc::default();
    let seen = told.clone();
    let w = Watch::new(move |n| seen.lock().unwrap().push(n), Arc::default());
    let ask = ask("a red ring", Kind::Object, 910_001);
    let a = make(&p.0, &FakeSecrets::default(), ask, &w).unwrap();
    let m = a.made.clone().unwrap();
    assert_eq!(
        (a.name.as_str(), m.by.as_str()),
        ("A red ring", "FLUX.2 klein 4B")
    );
    assert_eq!(
        (m.ask.say.as_str(), m.ask.seed),
        ("a red ring", Some(910_001))
    );
    assert_eq!(shelf::asset(&a.id).as_deref(), Some(&a));

    let png = file(&p, &a, "picture.png");
    let out = Pixels::read(&png).unwrap();
    assert_eq!(a.size, [out.w as f32, out.h as f32]);
    assert!(out.w < 180 && out.open(), "cropped to the ring");
    assert_eq!(
        out.at(out.w / 2, 6)[..3],
        [20, 60, 200],
        "cut by the program"
    );
    for name in ["picture.png", "thumb.png"] {
        let text = String::from_utf8_lossy(&file(&p, &a, name)).into_owned();
        assert!(text.contains("trainedAlgorithmicMedia"), "{name}");
    }
    assert!(!p.0.shelf.join(&a.id).join("like").exists());

    let words = asked(910_001);
    assert!(words.contains("a red ring. One single object"), "{words}");
    assert!(words.contains("light grey background"));
    assert!(words.contains("\"320\"") && words.contains("\"256\""));
    let told = told.lock().unwrap();
    assert!(told.windows(2).all(|w| w[0].part <= w[1].part), "{told:?}");
    assert!(told.iter().any(|n| n.line == "Painting"));
}

#[test]
fn when_the_program_for_it_fails_the_plain_ground_is_cut_by_us() {
    let p = Place::new("own-cut").with(&PICTURES);
    let program = p.0.folder().join("vision/bin/vision-cli.cmd");
    std::fs::write(program, "@exit /b 1\r\n").unwrap();
    let a = made(&p, ask("a red ring", Kind::Object, 910_002)).unwrap();
    let out = Pixels::read(&file(&p, &a, "picture.png")).unwrap();
    let edge = out.at(out.w / 2, 8);
    assert!(edge[0] > 190 && edge[3] == 255, "{edge:?}");
    assert_eq!(out.at(out.w / 2, out.h / 2)[3], 0);
}

#[test]
fn a_character_comes_again_after_its_first_picture() {
    let p = Place::new("character").with(&PICTURES);
    let first = made(&p, ask("a fox with a scarf", Kind::Character, 910_003)).unwrap();
    let kept = file(&p, &first, "like/first.png");
    let whole = Pixels::read(&kept).unwrap();
    assert_eq!(
        whole,
        ball(320, 256, 910_003),
        "as it was painted, with its ground"
    );
    let again = |id: &str, seed| {
        let mut a = ask("the fox waves", Kind::Character, seed);
        a.like = vec![id.into()];
        made(&p, a).unwrap()
    };
    let second = again(&first.id, 910_004);
    let third = again(&second.id, 910_005);
    for a in [&second, &third] {
        let own = Pixels::read(&file(&p, a, "like/first.png")).unwrap();
        assert_eq!(own, whole);
    }
    let words = asked(910_005);
    assert!(words.starts_with("The same character"));
    assert!(words.contains("like-0.png"));
    asked(910_003);
    asked(910_004);
    let mut gone = ask("the fox waves", Kind::Character, 1);
    gone.like = vec!["not-there".into()];
    assert!(made(&p, gone)
        .unwrap_err()
        .contains("no asset \"not-there\""));
}

#[test]
fn scenes_stay_whole_and_textures_are_asked_to_go_on() {
    let p = Place::new("scene").with(&PICTURES);
    let a = made(&p, ask("hills at dawn", Kind::Scene, 910_006)).unwrap();
    assert_eq!(a.size, [320.0, 256.0]);
    assert!(!asked(910_006).contains("--circular"));
    made(&p, ask("brushed steel", Kind::Texture, 910_007)).unwrap();
    assert!(asked(910_007).contains("--circular"));
}

#[test]
fn too_little_memory_is_tried_again_with_a_smaller_picture() {
    let p = Place::new("nomem").with(&PICTURES);
    let large = Ask {
        size: [1024, 1024],
        ..ask("NOMEM hills", Kind::Scene, 910_008)
    };
    let a = made(&p, large).unwrap();
    assert!(a.size[0] < 1000.0 && a.size[0] > 700.0, "{:?}", a.size);
    assert!(asked(910_008).contains("--max-vram"));
}

#[test]
fn a_program_that_fails_is_told_in_its_words_and_leaves_nothing() {
    let p = Place::new("fails").with(&PICTURES);
    let said = made(&p, ask("FAIL", Kind::Object, 1)).unwrap_err();
    assert!(said.contains("the weights are broken"), "{said}");
    assert!(!busy(&p.0));
    assert_eq!(std::fs::read_dir(&p.0.shelf).unwrap().count(), 0);
}

fn slow(p: &Place, w: &Watch, then: impl FnOnce()) -> (String, Duration) {
    std::thread::scope(|s| {
        let run = s.spawn(|| {
            let ask = ask("SLOW", Kind::Object, 2);
            make(&p.0, &FakeSecrets::default(), ask, w).unwrap_err()
        });
        let end = Instant::now() + Duration::from_secs(20);
        while !busy(&p.0) && Instant::now() < end {
            std::thread::sleep(Duration::from_millis(20));
        }
        std::thread::sleep(Duration::from_millis(700));
        let second = made(p, ask("another", Kind::Object, 3)).unwrap_err();
        assert_eq!(second, ONE);
        let began = Instant::now();
        then();
        (run.join().unwrap(), began.elapsed())
    })
}

#[test]
fn one_at_a_time_and_stop_works_at_once() {
    let p = Place::new("stop").with(&PICTURES);
    let stop = Arc::new(AtomicBool::new(false));
    let w = Watch::new(|_| {}, stop.clone());
    let (said, took) = slow(&p, &w, || stop.store(true, Ordering::Relaxed));
    assert_eq!(said, STOPPED);
    // Left alone the program would go on for 80 seconds.
    assert!(took < Duration::from_secs(30), "{took:?}");
    assert!(!busy(&p.0));
}

#[test]
fn nothing_is_made_while_a_recording_runs() {
    let p = Place::new("recording").with(&PICTURES);
    let take = p.0.takes.join("one");
    std::fs::create_dir_all(&take).unwrap();
    let mut held = None;
    let (said, _) = slow(&p, &Watch::default(), || {
        held = Some(Claim::take(&take).unwrap())
    });
    assert_eq!(said, RECORDING);
    let said = made(&p, ask("a ring", Kind::Object, 4)).unwrap_err();
    assert_eq!(said, RECORDING, "and none begins");
}

#[test]
fn a_model_is_made_from_a_picture_that_is_painted_first() {
    let p = Place::new("model").with(&PICTURES).with(&MODELS);
    let solid = |like: Vec<String>, seed| Ask {
        what: What::Model,
        like,
        ..ask("a red ring", Kind::Object, seed)
    };
    assert!(made(&p, solid(vec![], 5))
        .unwrap_err()
        .contains("not switched on"));
    let on = Change {
        models: Some(Models::Here),
        ..Change::default()
    };
    p.0.choose(on).unwrap();
    let a = made(&p, solid(vec![], 910_009)).unwrap();
    assert_eq!(a.kind, shelf::Kind::Model);
    assert_eq!(a.made.as_ref().unwrap().by, "FLUX.2 klein 4B and TRELLIS.2");
    assert!(asked(910_009).contains("from above and from the side"));
    assert!(shelf::model(&a.id).is_some(), "it can be drawn");
    let from = Pixels::read(&file(&p, &a, "like/first.png")).unwrap();
    assert!(from.open());
    for name in ["picture.png", "thumb.png"] {
        let text = String::from_utf8_lossy(&file(&p, &a, name)).into_owned();
        assert!(text.contains("trainedAlgorithmicMedia"), "{name}");
    }

    let ring = made(&p, ask("a red ring", Kind::Object, 910_010)).unwrap();
    asked(910_010);
    let from = Ask {
        say: "the ring as a model".into(),
        ..solid(vec![ring.id], 6)
    };
    let b = made(&p, from).unwrap();
    assert_eq!(b.made.unwrap().by, "TRELLIS.2");
}

#[test]
#[ignore = "TCURSOR_BENCH has the engines, and TCURSOR_ASKS is a file with a list of what to make"]
fn make_the_listed() {
    let list = std::fs::read(std::env::var("TCURSOR_ASKS").unwrap()).unwrap();
    let asks: Vec<Ask> = serde_json::from_slice(&list).unwrap();
    let bench = crate::make::setup::Bench::of_user();
    for ask in asks {
        let from = std::time::Instant::now();
        let say = ask.say.clone();
        match make(
            &bench,
            crate::platform::secrets().as_ref(),
            ask,
            &Watch::default(),
        ) {
            Ok(one) => println!("{} {:.0} s: {say}", one.id, from.elapsed().as_secs_f32()),
            Err(e) => println!("NOT {say}: {e}"),
        }
    }
}
