use super::{fetch, part_of, resume_from, Resume, Want, STOPPED};
use crate::process::fake_http::{Answer, Fake};
use crate::process::sha256::sha256_hex;
use std::cell::Cell;
use std::path::PathBuf;

fn body() -> Vec<u8> {
    (0..900_000u32).map(|i| (i * 7 % 251) as u8).collect()
}

struct Place(PathBuf);

impl Place {
    fn new(name: &str) -> Self {
        let dir = std::env::temp_dir().join(format!("tcursor-fetch-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        Self(dir)
    }
}

impl Drop for Place {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn get(f: &Fake, to: &std::path::Path, sha: &str, stop: &dyn Fn() -> bool) -> Result<(), String> {
    let want = Want {
        url: &format!("{}/a.bin", f.host),
        to,
        bytes: 900_000,
        sha256: sha,
    };
    fetch(&want, &|_, _| {}, stop)
}

#[test]
fn resume_decides_from_the_part_length_alone() {
    assert_eq!(resume_from(0, 1000), Resume::Restart);
    assert_eq!(resume_from(400, 1000), Resume::Range(400));
    assert_eq!(resume_from(1000, 1000), Resume::Complete);
    assert_eq!(resume_from(1001, 1000), Resume::Restart);
}

#[test]
fn a_connection_that_breaks_again_and_again_still_brings_the_whole_file() {
    let (p, own) = (Place::new("breaks"), body());
    let f = Fake::files(vec![("a.bin", own.clone())], Some(250_000));
    let to = p.0.join("a.bin");
    get(&f, &to, &sha256_hex(&own), &|| false).unwrap();
    assert_eq!(std::fs::read(&to).unwrap(), own);
    assert!(!part_of(&to).exists());
    let ranges: Vec<_> = f.asked().iter().map(|a| a.header("range")).collect();
    assert_eq!(ranges[0], None);
    assert_eq!(ranges[1].as_deref(), Some("bytes=250000-"));
    assert_eq!(ranges.len(), 4);
}

#[test]
fn it_stops_when_told_and_goes_on_from_there_later() {
    let (p, own) = (Place::new("stops"), body());
    let f = Fake::files(vec![("a.bin", own.clone())], None);
    let (to, asked) = (p.0.join("a.bin"), Cell::new(0));
    let soon = || {
        asked.set(asked.get() + 1);
        asked.get() > 3
    };
    assert_eq!(get(&f, &to, &sha256_hex(&own), &soon).unwrap_err(), STOPPED);
    let has = std::fs::metadata(part_of(&to)).unwrap().len();
    assert!(has > 0 && has < 900_000, "{has}");
    get(&f, &to, &sha256_hex(&own), &|| false).unwrap();
    assert_eq!(std::fs::read(&to).unwrap(), own);
    let from = f.asked()[1].header("range");
    assert_eq!(from, Some(format!("bytes={has}-")));
}

#[test]
fn a_file_that_is_another_one_is_thrown_away() {
    let (p, own) = (Place::new("other"), body());
    let f = Fake::files(vec![("a.bin", own)], None);
    let to = p.0.join("a.bin");
    let said = get(&f, &to, &"0".repeat(64), &|| false).unwrap_err();
    assert!(
        said.contains("a.bin is not the file it should be"),
        "{said}"
    );
    assert!(!to.exists() && !part_of(&to).exists());
}

#[test]
fn a_server_that_cannot_go_on_in_the_middle_starts_again() {
    let (p, own) = (Place::new("whole"), body());
    let all = own.clone();
    let f = Fake::new(move |_, _| Answer::new(200, all.clone()));
    let to = p.0.join("a.bin");
    std::fs::write(part_of(&to), vec![9; 1000]).unwrap();
    get(&f, &to, &sha256_hex(&own), &|| false).unwrap();
    assert_eq!(std::fs::read(&to).unwrap(), own);
}

#[test]
fn a_file_that_is_gone_is_said_at_once() {
    let p = Place::new("gone");
    let f = Fake::files(vec![], None);
    let said = get(&f, &p.0.join("a.bin"), "x", &|| false).unwrap_err();
    assert!(said.contains("not where it should be (404)"), "{said}");
    assert_eq!(f.asked().len(), 1);
}
