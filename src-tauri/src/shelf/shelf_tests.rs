use super::add::{add, keep, list, remove, rename};
use super::*;
use crate::edit::art::{patched, Art};
use serde_json::json;
use std::path::PathBuf;

fn room(tag: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("tcursor-shelf-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn png(file: &std::path::Path, w: u32, h: u32) {
    let mut enc = png::Encoder::new(std::fs::File::create(file).unwrap(), w, h);
    enc.set_color(png::ColorType::Rgba);
    enc.set_depth(png::BitDepth::Eight);
    let data: Vec<u8> = (0..w * h)
        .flat_map(|i| [255, 0, 0, if i % w < w / 2 { 255 } else { 0 }])
        .collect();
    enc.write_header().unwrap().write_image_data(&data).unwrap();
}

#[test]
fn a_picture_is_kept_once_and_can_be_named_and_taken_away() {
    let dir = room("picture");
    let (root, file) = (dir.join("shelf"), dir.join("My Fox (2).png"));
    png(&file, 40, 30);
    let a = add(&root, &file).unwrap();
    assert!(
        a.id.starts_with("my-fox-2-") && roots::plain(&a.id),
        "{}",
        a.id
    );
    assert_eq!(
        (a.kind, a.size, a.name.as_str()),
        (Kind::Picture, [40.0, 30.0], "My Fox (2)")
    );
    assert_eq!(add(&root, &file).unwrap(), a);
    assert_eq!(list(&root), [a.clone()]);
    let seen = image::read(&root.join(&a.id).join(PICTURE)).unwrap();
    assert_eq!(
        (&seen.data[..4], &seen.data[39 * 4..40 * 4]),
        (&[255, 0, 0, 255][..], &[0, 0, 0, 0][..])
    );
    assert!(root.join(&a.id).join(THUMB).is_file());
    assert_eq!(rename(&root, &a.id, " Fox ").unwrap().name, "Fox");
    assert_eq!(list(&root)[0].name, "Fox");
    remove(&root, &a.id).unwrap();
    assert!(list(&root).is_empty() && remove(&root, &a.id).is_err());
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn a_file_that_is_no_picture_leaves_nothing_behind() {
    let dir = room("faulty");
    let root = dir.join("shelf");
    std::fs::write(dir.join("a.png"), b"no picture").unwrap();
    std::fs::write(dir.join("b.exe"), b"no picture").unwrap();
    std::fs::write(dir.join("c.svg"), b"no picture").unwrap();
    for name in ["a.png", "b.exe", "c.svg", "gone.png"] {
        assert!(add(&root, &dir.join(name)).is_err(), "{name}");
    }
    assert_eq!(std::fs::read_dir(&root).map_or(0, |d| d.count()), 0);
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn a_moving_picture_keeps_its_frames_and_their_pace() {
    let dir = room("moving");
    let gif = dir.join("spin.gif");
    let made = crate::process::proc::ffcmd("ffmpeg")
        .args([
            "-v",
            "error",
            "-f",
            "lavfi",
            "-i",
            "testsrc=size=64x48:rate=10:duration=1",
        ])
        .arg(&gif)
        .status();
    assert!(made.unwrap().success());
    let root = dir.join("shelf");
    let a = add(&root, &gif).unwrap();
    assert_eq!(
        (a.kind, a.size, a.frames, a.fps),
        (Kind::Moving, [64.0, 48.0], 10, 10.0)
    );
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn an_svg_becomes_a_drawing_and_a_project_takes_its_own_copy_along() {
    let dir = room("drawing");
    let svg = dir.join("sun.svg");
    std::fs::write(
        &svg,
        "<svg viewBox='0 0 200 100'><g id='rays'><circle id='core' cx='50' cy='50' r='20' fill='tomato'/></g></svg>",
    )
    .unwrap();
    let (first, second) = (dir.join("one"), dir.join("two"));
    let a = add(&first.join("assets"), &svg).unwrap();
    assert_eq!((a.kind, a.size), (Kind::Drawing, [800.0, 400.0]));
    assert!(a.parts.iter().any(|p| p == "core"), "{:?}", a.parts);
    also(&first);
    let art = patched(&Art::default(), &json!({"like": a.id})).unwrap();
    assert!(art.all().iter().any(|p| p.id == "core"));
    let holds = json!({"parts": [{"id": "it", "kind": "picture", "asset": a.id}]});
    let holds = patched(&Art::default(), &holds).unwrap();
    // A kept graphic brings along what it uses, and so does the project it is used in.
    let kept = keep(&first.join("assets"), &holds, "With a sun").unwrap();
    assert_eq!(kept.parts, ["it"]);
    let uses = json!({"parts": [{"id": "all", "kind": "picture", "asset": kept.id}]});
    let uses = patched(&Art::default(), &uses).unwrap();
    bring(&second, std::iter::once(&uses));
    for id in [&a.id, &kept.id] {
        assert!(
            second.join("assets").join(id).join(DRAWING).is_file(),
            "{id}"
        );
    }
    assert!(missing(&uses).is_empty());
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn an_id_never_leads_out_of_the_shelf() {
    for id in ["", "..", "../x", "a/b", "a\\b", "C:", "A", &"a".repeat(65)] {
        assert!(!roots::plain(id) && asset(id).is_none(), "{id}");
    }
}

#[test]
#[ignore = "TCURSOR_ADD lists files, split by ;, and TCURSOR_SHELF is the folder they are put in"]
fn add_the_listed_files() {
    let root = PathBuf::from(std::env::var("TCURSOR_SHELF").unwrap());
    for file in std::env::var("TCURSOR_ADD").unwrap().split(';') {
        println!("{}", add(&root, std::path::Path::new(file)).unwrap().id);
    }
}
