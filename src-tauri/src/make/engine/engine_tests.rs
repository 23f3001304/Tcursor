use super::{pick, sd, trellis};
use crate::make::fake::Place;
use crate::make::fetch::PICTURES;
use crate::make::online::Which;
use crate::make::setup::{Change, Models, Pictures};
use crate::make::watch::{Now, Watch};
use crate::make::What;
use crate::ports::secrets::fake::FakeSecrets;
use crate::ports::secrets::{Secret, SecretPort};
use std::sync::{Arc, Mutex};

fn change(pictures: Option<Pictures>, models: Option<Models>) -> Change {
    Change {
        pictures,
        models,
        ..Change::default()
    }
}

#[test]
fn only_the_engine_that_was_picked_is_used_and_never_another_one() {
    let p = Place::new("pick");
    let s = FakeSecrets::default();
    let why = |what| pick(&p.0, &s, what).err().unwrap_or_default();
    assert!(why(What::Picture).contains("not set up yet"));
    assert!(why(What::Model).contains("not switched on"));

    s.put(Which::Google.key(), &Secret::new("k").unwrap())
        .unwrap();
    s.put(Which::Tripo.key(), &Secret::new("k").unwrap())
        .unwrap();
    assert!(
        why(What::Picture).contains("not set up yet"),
        "a key alone changes nothing"
    );

    p.0.choose(change(Some(Pictures::Google), None)).unwrap();
    assert_eq!(
        pick(&p.0, &s, What::Picture).unwrap().name(),
        "Google Nano Banana 3"
    );
    p.0.choose(change(Some(Pictures::Openai), Some(Models::Tripo)))
        .unwrap();
    assert!(why(What::Picture).contains("key for OpenAI is missing"));
    assert_eq!(pick(&p.0, &s, What::Model).unwrap().name(), "Tripo 3.5");

    p.0.choose(change(Some(Pictures::Here), Some(Models::Here)))
        .unwrap();
    let p = p.with(&PICTURES);
    assert_eq!(
        pick(&p.0, &s, What::Picture).unwrap().name(),
        "FLUX.2 klein 4B"
    );
    assert!(pick(&p.0, &s, What::Model).is_err());
}

#[test]
fn the_way_of_the_painter_is_read_from_its_bars() {
    assert_eq!(
        sd::counted("  |=====>    | 2/4 - 1.31s/it - ETA 00:03\x1b[K"),
        Some((2, 4))
    );
    assert_eq!(
        sd::counted("  |####| 1024/1024 - 2.1GB/s"),
        Some((1024, 1024))
    );
    assert_eq!(sd::counted("[I] loading a | b | c"), None);
    let told: Arc<Mutex<Vec<Now>>> = Arc::default();
    let seen = told.clone();
    let w = Watch::new(move |n| seen.lock().unwrap().push(n), Arc::default());
    let mut painted = false;
    for line in [
        "|##| 5/10 - x",
        "|=| 1/4 - x",
        "|=| 4/4 - x",
        "|=| 1/2 - x",
        "[I] done",
    ] {
        sd::heard(line, &mut painted, &w);
    }
    let told = told.lock().unwrap();
    let lines: Vec<&str> = told.iter().map(|n| n.line.as_str()).collect();
    assert_eq!(
        lines,
        [
            "Getting ready",
            "Painting",
            "Painting",
            "Finishing the picture"
        ]
    );
    assert!(told.windows(2).all(|w| w[0].part < w[1].part));
}

#[test]
fn the_way_of_the_sculptor_is_read_from_its_stages() {
    assert_eq!(trellis::stage("[4/7] shape SLAT flow (512)"), Some((4, 7)));
    assert_eq!(trellis::stage("[info] 4/7"), None);
}
