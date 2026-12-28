use super::*;
use crate::edit::effect::EffectKind;
use crate::export::looks::catalog::{catalog, Place};

fn doc() -> EditDoc {
    let region = |kind: &str| {
        let json = format!(r#"{{"id":"fx0","kind":"{kind}","start_ms":0,"end_ms":1000}}"#);
        serde_json::from_str(&json).expect("an effect")
    };
    EditDoc {
        effects: vec![region("blur"), region("spotlight")],
        ..EditDoc::default()
    }
}

#[test]
fn a_card_keeps_what_hides_private_things_and_drops_the_rest() {
    let kinds: Vec<EffectKind> = bare(&doc()).effects.iter().map(|e| e.kind).collect();
    assert_eq!(kinds, [EffectKind::Blur]);
}

#[test]
fn every_look_gets_what_it_needs_on_its_card() {
    for e in &catalog().looks {
        let k = sample(e, 500, 20_000);
        assert_eq!(k.rect.is_some(), e.needs.contains(&Need::Rect), "{}", e.key);
        assert_eq!(
            k.parts.is_empty(),
            !e.needs.contains(&Need::Parts),
            "{}",
            e.key
        );
        assert_eq!(
            k.stills.is_empty(),
            !e.needs.contains(&Need::Stills),
            "{}",
            e.key
        );
        assert!(k.stills.iter().all(|&ms| ms < 20_000));
        assert!((0.0..=e.secs).contains(&e.best_secs()), "{}", e.key);
    }
}

// The names of the cards of everything that is ready made.
fn ready_names() -> Vec<String> {
    use crate::edit::{made::recipes::ready, words::recipes::recipes};
    let all = recipes();
    let kinds = [
        ("text", &all.texts),
        ("style", &all.styles),
        ("motion", &all.motions),
        ("texture", &all.textures),
    ];
    let text = |(kind, list): (&'static str, &'static Vec<_>)| {
        let name =
            move |r: &crate::edit::words::recipes::Recipe| format!("free-text/{kind}/{}", r.key);
        list.iter().map(name)
    };
    let made = ready().all.iter().map(|r| format!("made/{}", r.key));
    made.chain(kinds.into_iter().flat_map(text)).collect()
}

#[test]
fn everything_ready_made_has_a_card() {
    for name in ready_names() {
        let c = card(&name).unwrap_or_else(|| panic!("{name}"));
        assert!((0.0..=c.secs).contains(&c.best), "{name}");
    }
    assert!(card("made/nothing").is_none() && card("nothing").is_none());
}

// A tool, not a check: draws the card of every look for the project it is given, or only those in TCURSOR_CARDS.
#[test]
#[ignore]
fn draw_every_card() {
    let var = |k: &str| std::env::var(k).unwrap_or_else(|_| panic!("set {k}"));
    let folder = var("TCURSOR_SHEET");
    let at = var("TCURSOR_AT").parse().expect("a time in ms");
    let out = PathBuf::from(&folder).join("shots");
    std::fs::create_dir_all(&out).expect("the output folder");
    let platform = crate::platform::current();
    let doc = bare(&crate::edit::seed::load_or_seed(&ProjectPaths {
        folder: PathBuf::from(&folder),
    }));
    let t = std::time::Instant::now();
    let mut cards = Cards::open(&folder, 360, &doc, platform.system.as_ref()).expect("cards");
    let opened = t.elapsed().as_millis();
    // A blur of what moves cannot be seen in a still, so it has no card.
    let stills = catalog().looks.iter().filter(|e| e.place != Place::Blur);
    let looks = stills.map(|e| e.key.clone());
    let names: Vec<String> = match std::env::var("TCURSOR_CARDS") {
        Ok(some) => some.split_whitespace().map(String::from).collect(),
        Err(_) => looks.chain(ready_names()).collect(),
    };
    for name in &names {
        let jpeg = cards.draw(card(name).expect("a card"), at).expect("a card");
        std::fs::write(out.join(format!("{}.jpg", name.replace('/', "~"))), jpeg).unwrap();
    }
    let all = t.elapsed().as_millis() - opened;
    eprintln!(
        "opened in {opened} ms, then {} ms a card",
        all as usize / names.len()
    );
}

#[test]
fn the_camera_moves_only_for_a_look_that_shows_what_was_there_before() {
    let moves = |key: &str| card::card(key).expect(key).moves;
    assert!(moves("made/trail"));
    assert!(!moves("made/paper"));
}
