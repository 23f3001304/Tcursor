use super::{get, missing, named, program, remove, room, size, whole, File, Pack};
use crate::make::fake::Place;
use crate::make::watch::{Now, Watch, STOPPED};
use crate::process::fake_http::Fake;
use crate::process::sha256::sha256_hex;
use flate2::{write::DeflateEncoder, Compression, Crc};
use std::io::Write;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

// A zip with every second file packed.
fn zip(files: &[(&str, &[u8])]) -> Vec<u8> {
    let (mut out, mut list) = (Vec::new(), Vec::new());
    for (i, (name, body)) in files.iter().enumerate() {
        let mut sum = Crc::new();
        sum.update(body);
        let packed = i % 2 == 0;
        let small = match packed {
            true => {
                let mut e = DeflateEncoder::new(Vec::new(), Compression::fast());
                e.write_all(body).unwrap();
                e.finish().unwrap()
            }
            false => body.to_vec(),
        };
        let mut head = vec![20, 0, 0, 0, if packed { 8 } else { 0 }, 0, 0, 0, 0, 0];
        for n in [sum.sum(), small.len() as u32, body.len() as u32] {
            head.extend(n.to_le_bytes());
        }
        head.extend((name.len() as u16).to_le_bytes());
        head.extend([0, 0]);
        list.extend(b"PK\x01\x02\x14\0");
        list.extend(&head);
        list.extend([0; 10]);
        list.extend((out.len() as u32).to_le_bytes());
        list.extend(name.as_bytes());
        out.extend(b"PK\x03\x04");
        out.extend(&head);
        out.extend(name.as_bytes());
        out.extend(small);
    }
    let start = out.len() as u32;
    out.extend(&list);
    out.extend(b"PK\x05\x06\0\0\0\0");
    out.extend([(files.len() as u16).to_le_bytes(); 2].concat());
    out.extend((list.len() as u32).to_le_bytes());
    out.extend(start.to_le_bytes());
    out.extend([0, 0]);
    out
}

fn pack(host: &str, files: &[(&'static str, &'static str, &[u8])]) -> &'static Pack {
    let one = |(name, to, body): &(&'static str, &'static str, &[u8])| File {
        url: format!("{host}/{name}").leak(),
        to,
        bytes: body.len() as u64,
        sha256: sha256_hex(body).leak(),
    };
    let files: Vec<File> = files.iter().map(one).collect();
    Box::leak(Box::new(Pack {
        key: "test",
        files: files.leak(),
    }))
}

fn weights() -> Vec<u8> {
    (0..700_000u32).map(|i| (i * 31 % 253) as u8).collect()
}

#[test]
fn everything_is_fetched_unpacked_and_can_be_taken_away_again() {
    let p = Place::new("fetch-all");
    let folder = p.0.folder();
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
        &f.host,
        &[
            ("e.zip", "sd", &engine),
            ("w.gguf", "pictures/w.gguf", &own),
        ],
    );
    assert_eq!(missing(&folder, pack), whole(pack));

    let told: Arc<Mutex<Vec<Now>>> = Arc::default();
    let seen = told.clone();
    let w = Watch::new(move |n| seen.lock().unwrap().push(n), Arc::default());
    get(&folder, pack, &w).unwrap();
    assert_eq!(missing(&folder, pack), 0);
    assert_eq!(std::fs::read(folder.join("pictures/w.gguf")).unwrap(), own);
    assert_eq!(
        std::fs::read(folder.join("sd/readme.txt")).unwrap(),
        [7; 5000]
    );
    let found = program(&folder, "sd", "sd-cli").unwrap();
    assert!(found.ends_with("bin/sd-cli.cmd"));
    assert!(!folder.join("sd.zip").exists());
    let told = told.lock().unwrap();
    assert!(told.windows(2).all(|w| w[0].part <= w[1].part));
    assert_eq!(told.last().unwrap().part, 1.0);
    assert!(told.last().unwrap().line.ends_with("of 1 MB"), "{told:?}");

    get(&folder, pack, &w).unwrap();
    assert_eq!(f.asked().len(), 2, "what is there is not fetched again");

    std::fs::write(folder.join("pictures/mine.txt"), "x").unwrap();
    remove(&folder, pack).unwrap();
    assert_eq!(missing(&folder, pack), whole(pack));
    assert!(folder.join("pictures/mine.txt").exists(), "not ours");
    assert!(!folder.join("sd").exists());
}

#[test]
fn a_stop_keeps_what_is_there_and_the_rest_is_less() {
    let p = Place::new("fetch-stop");
    let (folder, own) = (p.0.folder(), weights());
    let f = Fake::files(vec![("w.gguf", own.clone())], None);
    let pack = pack(&f.host, &[("w.gguf", "pictures/w.gguf", &own)]);
    let stop = Arc::new(AtomicBool::new(false));
    let now = stop.clone();
    let w = Watch::new(move |_| now.store(true, Ordering::Relaxed), stop);
    assert_eq!(get(&folder, pack, &w).unwrap_err(), STOPPED);
    let left = missing(&folder, pack);
    assert!(left > 0 && left < own.len() as u64, "{left}");
    remove(&folder, pack).unwrap();
    assert_eq!(missing(&folder, pack), own.len() as u64);
    assert!(!folder.exists());
}

#[test]
fn a_zip_that_leads_out_of_its_folder_is_not_unpacked() {
    let p = Place::new("fetch-out");
    let folder = p.0.folder();
    for name in ["../out.txt", "a/../../out.txt", "C:/out.txt", "/out.txt"] {
        let bad = zip(&[(name, b"x")]);
        let f = Fake::files(vec![("e.zip", bad.clone())], None);
        let pack = pack(&f.host, &[("e.zip", "sd", &bad)]);
        let said = get(&folder, pack, &Watch::default()).unwrap_err();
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

#[test]
fn the_list_names_fixed_versions_and_no_file_twice() {
    for (key, gb) in [("pictures", "5.4 GB"), ("models", "4.2 GB")] {
        let pack = named(key).unwrap();
        assert_eq!(size(whole(pack)), gb);
        for f in pack.files {
            assert!(f.url.starts_with("https://"), "{}", f.url);
            assert!(!f.url.contains("/main/") && !f.url.contains("/latest/"));
            assert_eq!(f.sha256.len(), 64);
            assert_eq!(pack.files.iter().filter(|g| g.to == f.to).count(), 1);
        }
    }
    assert!(named("all").is_none());
}
