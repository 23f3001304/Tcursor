use super::*;

const SIZE: (u32, u32) = (16, 9);

fn file(name: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!("tc-shape-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    dir.join("a.shape")
}

fn sheet(x: usize, y: usize, v: u8) -> Seen {
    let mut px = vec![0; (SIZE.0 * SIZE.1) as usize];
    for i in 0..3 {
        px[(y + i) * SIZE.0 as usize + x + i] = v;
    }
    Seen::Sheet(px)
}

#[test]
fn what_was_written_is_read_again() {
    let path = file("sheets");
    let mut w = Writer::new(&path, SIZE, 100).unwrap();
    let all = [
        (100, sheet(2, 1, 200)),
        (133, sheet(3, 1, 255)),
        (166, Seen::Nothing),
        (200, sheet(9, 5, 7)),
    ];
    for (ms, s) in &all {
        w.add(*ms, s.clone()).unwrap();
    }
    assert!(
        ShapeFilm::open(&path).is_none(),
        "it is there before it is finished"
    );
    w.done(400).unwrap();
    let mut f = ShapeFilm::open(&path).unwrap();
    assert_eq!(
        (f.head.from_ms, f.head.to_ms, f.head.size),
        (100, 400, SIZE)
    );
    assert_eq!(f.nth(99), None);
    for (ms, s) in all {
        let nth = f.nth(ms + 5).unwrap();
        assert_eq!(f.picture(nth), Some(s), "at {ms}");
    }
    let [x, y, w, h] = f.head.around;
    let near = |a: f32, b: f32| (a - b).abs() < 1e-5;
    assert!(
        near(x, 2.0 / 16.0) && near(y, 1.0 / 9.0) && near(w, 10.0 / 16.0) && near(h, 7.0 / 9.0)
    );
}

#[test]
fn a_shape_that_stays_is_kept_once() {
    let path = file("still");
    let mut w = Writer::new(&path, SIZE, 0).unwrap();
    for ms in 0..50 {
        w.add(ms * 33, Seen::Box([0.1, 0.2, 0.3, 0.4])).unwrap();
    }
    w.add(1700, Seen::Box([0.1, 0.3, 0.3, 0.4])).unwrap();
    w.done(2000).unwrap();
    let mut f = ShapeFilm::open(&path).unwrap();
    assert_eq!(f.many(), 2);
    assert_eq!(f.picture(0), Some(Seen::Box([0.1, 0.2, 0.3, 0.4])));
    assert_eq!(f.nth(1699), Some(0));
    assert_eq!(f.nth(9000), Some(1));
}

#[test]
fn a_file_that_is_cut_off_is_no_film() {
    let path = file("half");
    let mut w = Writer::new(&path, SIZE, 0).unwrap();
    w.add(0, sheet(1, 1, 9)).unwrap();
    w.done(100).unwrap();
    let all = std::fs::read(&path).unwrap();
    std::fs::write(&path, &all[..all.len() - 3]).unwrap();
    assert!(ShapeFilm::open(&path).is_none());
    std::fs::write(
        &path,
        b"something else that is long enough to have a head of its own, surely",
    )
    .unwrap();
    assert!(ShapeFilm::open(&path).is_none());
}

#[test]
fn what_is_stopped_leaves_nothing() {
    let path = file("stopped");
    let mut w = Writer::new(&path, SIZE, 0).unwrap();
    w.add(0, sheet(1, 1, 9)).unwrap();
    w.drop_it();
    let left = std::fs::read_dir(path.parent().unwrap()).unwrap().count();
    assert_eq!(left, 0);
}
