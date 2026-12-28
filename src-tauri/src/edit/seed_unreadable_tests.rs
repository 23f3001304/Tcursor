use super::*;
use crate::edit::commands::apply_saved;
use crate::edit::ops::api::EditOp;
use std::os::windows::fs::OpenOptionsExt;

fn project(name: &str) -> ProjectPaths {
    let paths = ProjectPaths {
        folder: std::env::temp_dir().join(format!("tcursor_unreadable_{name}")),
    };
    let _ = std::fs::remove_dir_all(&paths.folder);
    paths.ensure().unwrap();
    let mut doc = EditDoc {
        version: DOC_VERSION,
        clip_ms: 60_000,
        ..Default::default()
    };
    crate::edit::ops::api::apply(
        &mut doc,
        EditOp::AddZoom {
            at_ms: 1000,
            dur_ms: 2000,
        },
    );
    doc.save(&paths.edit()).unwrap();
    paths
}

fn held(paths: &ProjectPaths) -> std::fs::File {
    const SHARE_DELETE_ONLY: u32 = 4;
    std::fs::OpenOptions::new()
        .read(true)
        .share_mode(SHARE_DELETE_ONLY)
        .open(paths.edit())
        .unwrap()
}

#[test]
fn opening_a_project_whose_edits_cannot_be_read_never_overwrites_them() {
    let paths = project("open");
    let file = held(&paths);
    let _ = load_or_seed(&paths);
    drop(file);
    let doc = EditDoc::load(&paths.edit()).unwrap();
    assert_eq!(doc.zooms.len(), 1);
    let _ = std::fs::remove_dir_all(&paths.folder);
}

#[test]
fn edits_that_make_no_sense_are_kept_beside_the_new_ones_and_told_about_once() {
    let paths = project("broken");
    let told = || crate::edit::commands::edit_lost(paths.folder.to_string_lossy().into_owned());
    assert_eq!((load_or_seed(&paths).zooms.len(), told()), (1, false));
    std::fs::write(paths.edit(), b"{ \"version\": ").unwrap();
    assert!(load_or_seed(&paths).zooms.is_empty());
    let kept = std::fs::read(paths.folder.join("edit.json.corrupt")).unwrap();
    assert_eq!(kept, b"{ \"version\": ");
    assert_eq!((told(), told()), (true, false));
    let _ = std::fs::remove_dir_all(&paths.folder);
}

#[test]
fn an_edit_on_a_project_whose_edits_cannot_be_read_fails_and_keeps_them() {
    let paths = project("edit");
    let folder = paths.folder.to_string_lossy().into_owned();
    let file = held(&paths);
    let got = apply_saved(
        &folder,
        EditOp::AddCut {
            start_ms: 0,
            end_ms: 1000,
        },
    );
    drop(file);
    let doc = EditDoc::load(&paths.edit()).unwrap();
    assert_eq!((got.is_err(), doc.zooms.len()), (true, 1));
    let _ = std::fs::remove_dir_all(&paths.folder);
}

#[test]
fn a_file_that_is_busy_for_a_moment_is_read_when_it_is_free_again() {
    let paths = project("moment");
    let file = held(&paths);
    let free = std::thread::spawn(move || {
        std::thread::sleep(std::time::Duration::from_millis(60));
        drop(file);
    });
    let doc = load_or_seed(&paths);
    free.join().unwrap();
    assert_eq!(doc.zooms.len(), 1);
    let _ = std::fs::remove_dir_all(&paths.folder);
}
