use super::{size, whole, ALL};

// The names people read, for each key.
const COPY: &str = include_str!("../../../src/editor/shell/settings/models/copy.ts");

#[test]
fn every_file_is_one_that_can_be_trusted_and_none_comes_twice() {
    for pack in ALL {
        for f in pack.files {
            assert!(f.url.starts_with("https://"), "{}", f.url);
            assert!(!f.url.contains("/latest/"), "{}", f.url);
            assert_eq!(f.sha256.len(), 64, "{}", f.url);
            assert!(f.sha256.chars().all(|c| matches!(c, '0'..='9' | 'a'..='f')));
            assert!(f.bytes > 1000, "{}", f.url);
            assert_eq!(pack.files.iter().filter(|g| g.to == f.to).count(), 1);
            let packed = f.url.ends_with(".zip") || f.url.ends_with(".whl");
            assert_eq!(f.zip(), packed, "{}", f.url);
        }
        // Speech models are on the main branch over there. Their hash is what holds them.
        let fixed = |url: &str| !url.contains("/main/");
        assert!(pack.key.starts_with("captions") || pack.files.iter().all(|f| fixed(f.url)));
    }
}

// INVARIANT: they lie in one folder, so two packs that write to the same place must mean the same file.
#[test]
fn what_two_packs_share_is_the_same_file() {
    let all = || ALL.into_iter().flat_map(|p| p.files);
    for f in all() {
        for g in all().filter(|g| g.to == f.to) {
            assert_eq!((f.url, f.bytes, f.sha256), (g.url, g.bytes, g.sha256));
        }
        let inside = |g: &&super::File| g.to != f.to && g.to.starts_with(&format!("{}/", f.to));
        assert!(all().find(inside).is_none(), "{} lies in another one", f.to);
    }
}

#[test]
fn every_pack_has_a_key_of_its_own_and_words_for_people() {
    for pack in ALL {
        assert_eq!(ALL.iter().filter(|p| p.key == pack.key).count(), 1);
        let named = COPY.contains(&format!("\n  {}: {{", pack.key))
            || COPY.contains(&format!("\n  \"{}\": {{", pack.key));
        assert!(named, "{} has no name in copy.ts", pack.key);
        for need in pack.needs {
            assert!(ALL.iter().any(|p| p.key == need.key));
            assert!(need.needs.is_empty(), "one step is enough");
        }
    }
}

#[test]
fn sizes_are_the_ones_people_were_told() {
    let told = |key: &str| size(whole(ALL.iter().find(|p| p.key == key).unwrap()));
    for (key, says) in [
        ("finding", "176 MB"),
        ("pictures", "5.4 GB"),
        ("models", "4.2 GB"),
        ("eyes", "4.7 GB"),
        ("eyes-large", "8.3 GB"),
    ] {
        assert_eq!(told(key), says, "{key}");
    }
}
