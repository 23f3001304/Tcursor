use super::add::{add, keep, list, remove, rename};
use super::*;
use crate::edit::art::ready::photos::PHOTOS;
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

// Footage is far too large as PNG: half a minute of it would take gigabytes.
#[test]
fn film_without_holes_is_kept_large_and_long_as_jpeg() {
    let dir = room("film");
    let (root, mp4) = (dir.join("shelf"), dir.join("street.mp4"));
    let made = crate::process::proc::ffcmd("ffmpeg")
        .args(["-v", "error", "-y", "-f", "lavfi", "-i"])
        .arg("color=c=0x20c040:s=1920x1080:r=5:d=14")
        .args(["-pix_fmt", "yuv420p"])
        .arg(&mp4)
        .status();
    assert!(made.unwrap().success());
    let a = add(&root, &mp4).unwrap();
    assert_eq!(
        (a.kind, a.size, a.frames),
        (Kind::Moving, [1920.0, 1080.0], 70)
    );
    let first = root.join(&a.id).join(FRAMES).join("0001.jpg");
    let seen = super::image::read(&first).unwrap();
    assert_eq!(seen.size, [1920, 1080]);
    let [r, g, b, clear] = seen.data[..4].try_into().unwrap();
    assert!(
        clear == 255 && r < 60 && g > 170 && (40..90).contains(&b),
        "{r} {g} {b}"
    );
    let _ = std::fs::remove_dir_all(dir);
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

#[test]
fn a_model_is_kept_with_what_lies_beside_it_whatever_the_names() {
    let dir = room("model");
    let own = dir.join("one");
    let root = own.join("assets");
    also(&own);
    let file = dir.join("model.obj");
    let body =
        "mtllib model.mtl\nv 0 0 0\nv 1 0 0\nv 1 1 0\nv 0 1 1\nusemtl red\nf 1 2 3\nf 1 3 4\n";
    std::fs::write(&file, body).unwrap();
    let paint =
        |tone: &str| std::fs::write(dir.join("model.mtl"), format!("newmtl red\nKd {tone}\n"));
    paint("1 0 0").unwrap();
    let red = add(&root, &file).unwrap();
    assert_eq!(red.kind, Kind::Model);
    assert!(model(&red.id).is_some());
    assert_eq!(add(&root, &file).unwrap(), red);
    // Only the paint beside it is new, and still it is another one.
    paint("0 0 1").unwrap();
    let blue = add(&root, &file).unwrap();
    assert_ne!(blue.id, red.id);
    assert!(model(&blue.id).is_some());
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn dropped_files_become_assets_and_what_a_model_needs_stays_with_it() {
    let dir = room("dropped");
    let (own, wait) = (dir.join("one"), dir.join("wait"));
    let root = own.join("assets");
    also(&own);
    png(&dir.join("wood.png"), 8, 8);
    png(&dir.join("fox.png"), 8, 8);
    let body = "mtllib chair.mtl\nv 0 0 0\nv 1 0 0\nv 1 1 0\nvt 0 0\nvt 1 0\nvt 1 1\nusemtl w\nf 1/1 2/2 3/3\n";
    let files: [(&str, Vec<u8>); 5] = [
        ("wood.png", std::fs::read(dir.join("wood.png")).unwrap()),
        ("fox.png", std::fs::read(dir.join("fox.png")).unwrap()),
        (
            "chair.mtl",
            b"newmtl w\nKd 1 1 1\nmap_Kd textures/wood.png\n".to_vec(),
        ),
        ("chair.obj", body.into()),
        ("../out.png", b"no".to_vec()),
    ];
    let names = files.each_ref().map(|(n, _)| n.to_string());
    for (i, (_, bytes)) in files.iter().enumerate() {
        add::dropped::lay(&wait, i, bytes).unwrap();
    }
    let got = add::dropped::take(&root, &wait, &names);
    let all: Vec<&str> = got.assets.iter().map(|a| a.name.as_str()).collect();
    assert_eq!(all, ["chair", "fox"]);
    assert!(got.missed.unwrap().contains("out.png"));
    assert!(root
        .join(&got.assets[0].id)
        .join("model/textures/wood.png")
        .is_file());
    assert!(!wait.exists() && !dir.join("out.png").exists());
    assert!(add::dropped::room("../x").is_err() && add::dropped::room("a1b2").is_ok());
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn a_drawing_with_a_chart_cannot_stand_in_a_stage() {
    let dir = room("paper");
    let root = dir.join("assets");
    also(&dir);
    let chart = json!({"data": {"t": [["May", 3]]}, "parts": [{"id": "sales", "kind": "chart", "chart": {"kind": "bars"}}]});
    let chart = patched(&Art::default(), &chart).unwrap();
    let kept = keep(&root, &chart, "Sales").unwrap();
    let on = |outer: &str| {
        let inner = json!([{"id": "logo", "kind": "picture", "asset": kept.id}]);
        let all = json!({"parts": [{"kind": outer, "parts": inner}]});
        patched(&Art::default(), &all)
    };
    let why = on("stage").unwrap_err();
    assert!(why.contains("\"logo\" with its \"sales\""), "{why}");
    assert!(on("group").is_ok());
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn the_photos_that_come_along_are_there_without_a_file_and_are_never_missing() {
    for p in &PHOTOS {
        let a = asset(p.id).unwrap();
        let (_, i) = image(p.id, 0.0).unwrap();
        assert_eq!(i.size.map(|v| v as f32), a.size, "{}", p.id);
        assert!(
            a.size[0] >= 400.0 && a.size[1] >= 250.0 && i.data.len() == i.size[0] * i.size[1] * 4
        );
        let clear = i.data.chunks_exact(4).filter(|c| c[3] == 0).count() * 4;
        if p.cut {
            let part = clear as f32 / i.data.len() as f32;
            assert!(
                (0.1..0.75).contains(&part),
                "{} has no ground: {part}",
                p.id
            );
            assert!(i
                .data
                .chunks_exact(4)
                .all(|c| c[..3].iter().all(|v| *v <= c[3])));
        } else {
            assert_eq!(clear, 0, "{} has no holes", p.id);
        }
    }
}

#[test]
fn a_picture_out_of_focus_is_taken_smaller_with_the_same_light_in_it() {
    assert_eq!([0.0, 3.0, 7.0, 30.0, 900.0].map(coarse), [1, 1, 2, 8, 64]);
    let (_, whole) = image("@photo-orange", 0.0).unwrap();
    let light = |i: &Image| {
        let sum = i.data.chunks_exact(4).map(|c| c[3] as f64).sum::<f64>();
        sum / 255.0
    };
    for framed in [false, true] {
        let small = smaller("@photo-orange", 0, &whole, 8, framed).unwrap();
        let room = if framed { 2 * ROOM } else { 0 };
        assert_eq!(small.size, whole.size.map(|v| v.div_ceil(8) + room));
        let part = light(&small) * 64.0 / light(&whole);
        assert!((part - 1.0).abs() < 0.01, "{part}");
        if framed {
            assert!(small.data[..small.size[0] * 4 * ROOM]
                .iter()
                .all(|v| *v == 0));
        }
    }
}
