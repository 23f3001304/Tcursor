use super::{split, Halves, NO_CUTTER, OPEN};
use crate::make::clean::Pixels;
use crate::make::fake::{ball, Place};
use crate::make::job::make;
use crate::make::online::Which;
use crate::make::packs::PICTURES;
use crate::make::setup::{Change, Pictures};
use crate::make::watch::Watch;
use crate::make::{Ask, Kind};
use crate::ports::secrets::fake::FakeSecrets;
use crate::ports::secrets::{Secret, SecretPort};
use crate::shelf::Asset;

fn photo(p: &Place, seed: u32, kind: Kind) -> Asset {
    let ask = Ask {
        say: "a red ring on a wall".into(),
        kind,
        seed: Some(seed),
        size: [320, 256],
        ..Ask::default()
    };
    make(&p.0, &FakeSecrets::default(), ask, &Watch::default()).unwrap()
}

fn apart(p: &Place, id: &str, thing: &str) -> Result<Halves, String> {
    split(&p.0, &FakeSecrets::default(), id, thing, &Watch::default())
}

fn read(p: &Place, a: &Asset) -> Pixels {
    let file = p.0.shelf.join(&a.id).join("picture.png");
    Pixels::read(&std::fs::read(file).unwrap()).unwrap()
}

#[test]
fn both_halves_are_as_large_as_the_picture_and_the_place_is_kept_as_it_was() {
    let p = Place::new("split").with(&PICTURES);
    let whole = photo(&p, 930_001, Kind::Photo);
    let h = apart(&p, &whole.id, "the red ring").unwrap();
    assert_eq!([h.front.size, h.back.size], [whole.size; 2]);
    assert_eq!(h.back.name, "Behind the red ring");
    let (front, back) = (read(&p, &h.front), read(&p, &h.back));
    assert!(front.open() && !back.open());
    assert_eq!(front.at(2, 2)[3], 0);
    assert_eq!(back.at(2, 2), ball(320, 256, 930_001).at(2, 2));
}

#[test]
fn it_says_what_it_cannot_take_apart() {
    let p = Place::new("split-no").with(&PICTURES);
    let cut = photo(&p, 930_002, Kind::Object);
    let no = |id: &str, thing: &str| apart(&p, id, thing).err().unwrap();
    assert_eq!(no(&cut.id, "the ring"), OPEN);
    assert!(no("not-there", "the ring").contains("no asset"));
    assert!(no(&cut.id, " ").contains("in a few words"));

    // A service paints, and nothing for it lies on this computer.
    std::fs::remove_dir_all(p.0.folder()).unwrap();
    let by_google = Change {
        pictures: Some(Pictures::Google),
        ..Change::default()
    };
    p.0.choose(by_google).unwrap();
    let keys = FakeSecrets::default();
    keys.put(Which::Google.key(), &Secret::new("k").unwrap())
        .unwrap();
    let e = split(&p.0, &keys, &cut.id, "the ring", &Watch::default());
    assert_eq!(e.err().unwrap(), NO_CUTTER);
}
