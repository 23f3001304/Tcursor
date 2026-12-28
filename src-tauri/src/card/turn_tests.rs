use super::*;
use std::path::PathBuf;

fn place(name: &str) -> PathBuf {
    let own = std::env::temp_dir().join(format!("tc-turn-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&own);
    own
}

const BUSY: &str = "busy";

fn now(folder: &Path, with: With) -> Result<File, String> {
    seeing(folder, with, &mut || Err(BUSY.into()))
}

#[test]
fn programs_that_find_shapes_run_side_by_side_and_the_large_one_alone() {
    let own = place("sides");
    let two = [
        now(&own, With::Others).unwrap(),
        now(&own, With::Others).unwrap(),
    ];
    assert_eq!(now(&own, With::Nobody).err().as_deref(), Some(BUSY));
    drop(two);
    let large = now(&own, With::Nobody).unwrap();
    for with in [With::Others, With::Nobody] {
        assert_eq!(now(&own, with).err().as_deref(), Some(BUSY), "{with:?}");
    }
    drop(large);
    assert!(now(&own, With::Others).is_ok());
    let _ = std::fs::remove_dir_all(own);
}

#[test]
fn whoever_waits_goes_on_as_soon_as_the_other_one_is_done() {
    let own = place("waits");
    let mut first = Some(now(&own, With::Nobody).unwrap());
    let mut asked = 0;
    let next = seeing(&own, With::Others, &mut || {
        asked += 1;
        first.take();
        Ok(())
    });
    assert!(next.is_ok());
    assert_eq!(asked, 1);
    let _ = std::fs::remove_dir_all(own);
}
