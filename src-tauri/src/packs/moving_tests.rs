use super::super::fetch::STOPPED;
use super::shift;
use crate::packs::fake::Folder;
use std::cell::{Cell, RefCell};
use std::path::Path;

fn filled(folder: &Path) {
    for (name, body) in [("a.gguf", vec![1; 9000]), ("sd/bin/x.dll", vec![2; 70])] {
        let file = folder.join(name);
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        std::fs::write(file, body).unwrap();
    }
}

fn whole(folder: &Path) -> bool {
    let is = |name: &str, body: Vec<u8>| std::fs::read(folder.join(name)).is_ok_and(|b| b == body);
    is("a.gguf", vec![1; 9000]) && is("sd/bin/x.dll", vec![2; 70])
}

const FINE: &dyn Fn() -> Result<(), String> = &|| Ok(());

#[test]
fn everything_goes_to_the_new_folder_and_nothing_stays_behind() {
    let p = Folder::new("move");
    let (from, to) = (p.0.join("old"), p.0.join("new"));
    filled(&from);
    shift(&from, &to, FINE, &|_| {}, &|| false).unwrap();
    assert!(whole(&to) && !from.exists());

    // Into a folder that is there already it is copied.
    let (from, to) = (to, p.0.join("third"));
    std::fs::create_dir_all(&to).unwrap();
    std::fs::write(to.join("mine.txt"), "x").unwrap();
    let told = RefCell::new(Vec::new());
    shift(
        &from,
        &to,
        FINE,
        &|far| told.borrow_mut().push(far),
        &|| false,
    )
    .unwrap();
    assert!(whole(&to) && !from.exists() && to.join("mine.txt").exists());
    assert!(told.borrow().is_sorted());
    assert_eq!(told.borrow().last(), Some(&1.0));
}

#[test]
fn a_stop_or_an_error_leaves_the_old_folder_as_it_was() {
    let p = Folder::new("move-stop");
    let (from, to) = (p.0.join("old"), p.0.join("new"));
    filled(&from);
    let bad = || Err("no".to_string());
    assert_eq!(
        shift(&from, &to, &bad, &|_| {}, &|| false).unwrap_err(),
        "no"
    );
    assert!(whole(&from) && !to.exists());

    std::fs::create_dir_all(&to).unwrap();
    std::fs::write(to.join("mine.txt"), "x").unwrap();
    let only_mine = || std::fs::read_dir(&to).unwrap().count() == 1;
    assert_eq!(
        shift(&from, &to, &bad, &|_| {}, &|| false).unwrap_err(),
        "no"
    );
    assert!(whole(&from) && only_mine());
    let stop = Cell::new(false);
    let said = shift(&from, &to, FINE, &|_| stop.set(true), &|| stop.get());
    assert_eq!(said.unwrap_err(), STOPPED);
    assert!(whole(&from) && only_mine());
}

#[test]
fn nothing_is_written_over_and_no_folder_goes_into_itself() {
    let p = Folder::new("move-over");
    let (from, to) = (p.0.join("old"), p.0.join("new"));
    filled(&from);
    std::fs::create_dir_all(&to).unwrap();
    std::fs::write(to.join("a.gguf"), "mine").unwrap();
    let said = shift(&from, &to, FINE, &|_| {}, &|| false).unwrap_err();
    assert!(said.contains("is there already"), "{said}");
    assert_eq!(std::fs::read(to.join("a.gguf")).unwrap(), b"mine");
    assert!(shift(&from, &from.join("in"), FINE, &|_| {}, &|| false).is_err());
    assert!(whole(&from));
    let kept = Cell::new(false);
    let keep = || {
        kept.set(true);
        Ok(())
    };
    shift(&p.0.join("nothing"), &to, &keep, &|_| {}, &|| false).unwrap();
    assert!(
        kept.get(),
        "a new place is kept also when there is nothing to move"
    );
}
