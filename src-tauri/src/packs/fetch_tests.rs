use super::{get, missing, program, remove, room, whole, STOPPED};
use crate::packs::fake::{pack, zip, Folder};
use crate::process::fake_http::Fake;
use std::cell::{Cell, RefCell};

fn weights() -> Vec<u8> {
    (0..700_000u32).map(|i| (i * 31 % 253) as u8).collect()
}

const NONE: &dyn Fn(&crate::packs::File) -> bool = &|_| false;

#[test]
fn everything_is_fetched_unpacked_and_can_be_taken_away_again() {
    let p = Folder::new("fetch-all");
    let folder = p.0.join("models");
    let engine = zip(&[
        ("bin/", b""),
        ("bin/sd-cli.cmd", b"@exit"),
        ("readme.txt", &[7; 5000]),
        ("bin/deep/more.dll", &[1; 300]),
    ]);
    let own = weights();
    let f = Fake::files(
        vec![("e.zip", engine.clone()), ("w.gguf", own.clone())],
        None,
    );
    let pack = pack(
        "all",
        &f.host,
        &[
            ("e.zip", "sd", &engine),
            ("w.gguf", "pictures/w.gguf", &own),
        ],
    );
    assert_eq!(missing(&folder, pack), whole(pack));

    let told = RefCell::new(Vec::new());
    let tell = |have: u64| told.borrow_mut().push(have);
    get(&folder, pack, &tell, &|| false).unwrap();
    assert_eq!(missing(&folder, pack), 0);
    assert_eq!(std::fs::read(folder.join("pictures/w.gguf")).unwrap(), own);
    assert_eq!(
        std::fs::read(folder.join("sd/readme.txt")).unwrap(),
        [7; 5000]
    );
    let found = program(&folder, "sd", "sd-cli").unwrap();
    assert!(found.ends_with("bin/sd-cli.cmd"));
    assert!(!folder.join("sd.zip").exists());
    assert!(told.borrow().is_sorted());
    assert_eq!(told.borrow().last(), Some(&whole(pack)));

    get(&folder, pack, &tell, &|| false).unwrap();
    assert_eq!(f.asked().len(), 2, "what is there is not fetched again");
    // A virus scanner takes programs away.
    std::fs::remove_file(found).unwrap();
    assert_eq!(missing(&folder, pack), engine.len() as u64);

    std::fs::write(folder.join("pictures/mine.txt"), "x").unwrap();
    remove(&folder, pack, NONE).unwrap();
    assert_eq!(missing(&folder, pack), whole(pack));
    assert!(folder.join("pictures/mine.txt").exists(), "not ours");
    assert!(!folder.join("sd").exists());
}

#[test]
fn a_stop_keeps_what_is_there_and_the_rest_is_less() {
    let p = Folder::new("fetch-stop");
    let (folder, own) = (p.0.join("models"), weights());
    let f = Fake::files(vec![("w.gguf", own.clone())], None);
    let pack = pack("stop", &f.host, &[("w.gguf", "pictures/w.gguf", &own)]);
    let stop = Cell::new(false);
    let said = get(&folder, pack, &|_| stop.set(true), &|| stop.get());
    assert_eq!(said.unwrap_err(), STOPPED);
    let left = missing(&folder, pack);
    assert!(left > 0 && left < own.len() as u64, "{left}");
    remove(&folder, pack, NONE).unwrap();
    assert_eq!(missing(&folder, pack), own.len() as u64);
    assert!(!folder.exists());
}

#[test]
fn a_zip_that_leads_out_of_its_folder_is_not_unpacked() {
    let p = Folder::new("fetch-out");
    let folder = p.0.join("models");
    for name in ["../out.txt", "a/../../out.txt", "C:/out.txt", "/out.txt"] {
        let bad = zip(&[(name, b"x")]);
        let f = Fake::files(vec![("e.zip", bad.clone())], None);
        let pack = pack("out", &f.host, &[("e.zip", "sd", &bad)]);
        let said = get(&folder, pack, &|_| {}, &|| false).unwrap_err();
        assert!(said.contains("cannot be read"), "{name}: {said}");
        assert!(missing(&folder, pack) > 0);
        assert!(!folder.join("out.txt").exists() && !folder.join("../out.txt").exists());
    }
}

#[test]
fn a_full_disk_is_said_before_anything_is_fetched() {
    let folder = std::path::Path::new("D:/x");
    let said = room(folder, 5_000_000_000, Some(3_000_000_000)).unwrap_err();
    assert!(
        said.contains("6.1 GB are needed and 3.0 GB are free"),
        "{said}"
    );
    assert_eq!(room(folder, 5_000_000_000, Some(9_000_000_000)), Ok(()));
    let here = crate::platform::free_bytes(&std::env::temp_dir()).unwrap();
    assert!(here > 0);
}
