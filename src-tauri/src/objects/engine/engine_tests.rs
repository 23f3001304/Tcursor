use super::person::middle;
use super::planes;
use super::thing::{back, by_field};
use crate::edit::model::EditDoc;
use crate::objects::eyes::{Ask, Program};
use crate::objects::film::{Seen, ShapeFilm};
use crate::objects::job::{find, missing, Bench};
use crate::objects::watch::Watch;
use crate::session::paths::ProjectPaths;
use std::path::{Path, PathBuf};
use std::process::Command;

#[test]
fn a_picture_fills_its_box_and_its_borders_go_on() {
    // Two points beside each other, red and blue.
    let rgb = [255, 0, 0, 0, 0, 255];
    let t = planes(&rgb, (2, 1), (8, 4), [2, 1, 4, 2], |_, v| v);
    assert_eq!((t.shape.clone(), t.data.len()), (vec![1, 3, 4, 8], 96));
    let at = |c: usize, x: usize, y: usize| t.data[c * 32 + y * 8 + x];
    assert_eq!((at(0, 0, 0), at(2, 0, 0)), (1.0, 0.0));
    assert_eq!((at(0, 7, 3), at(2, 7, 3)), (0.0, 1.0));
    assert!((at(0, 3, 1) - 0.75).abs() < 1e-6, "{}", at(0, 3, 1));
}

#[test]
fn a_webcam_of_any_shape_lies_in_the_middle() {
    assert_eq!(middle((1280, 720)), [0, 24, 1280, 720]);
    assert_eq!(middle((640, 480)), [128, 0, 1024, 768]);
    assert_eq!(middle((720, 1280)), [424, 0, 432, 768]);
}

#[test]
fn planes_become_fields() {
    // Three planes of two fields.
    assert_eq!(
        by_field(&[1.0, 2.0, 3.0, 4.0, 5.0, 6.0], 2),
        [1.0, 3.0, 5.0, 2.0, 4.0, 6.0]
    );
}

#[test]
fn the_oldest_stands_in_while_there_are_too_few() {
    assert_eq!(back(2, 4).collect::<Vec<_>>(), [0, 1, 1, 1]);
    assert_eq!(back(9, 3).collect::<Vec<_>>(), [0, 1, 2]);
    assert_eq!(back(0, 2).collect::<Vec<_>>(), [0, 0]);
}

const MODELS: &str = "TCURSOR_REAL_EYES";

fn the_real_ones(models: &Path, ask: &Ask) -> Result<Program, String> {
    let mut c = Command::new(std::env::current_exe().unwrap());
    c.args(["--ignored", "--exact", "--nocapture", "--test-threads=1"]);
    c.arg("objects::engine::tests::program").env(MODELS, models);
    Program::start(c, ask)
}

// Not a test: the program with the models, inside of this one.
#[test]
#[ignore]
fn program() {
    let Some(models) = std::env::var_os(MODELS).map(PathBuf::from) else {
        return;
    };
    crate::objects::answer(&models);
}

#[test]
#[ignore = "TCURSOR_BENCH has the models, and TCURSOR_SHEET is a project with objects"]
fn find_all_in_the_given_project() {
    let folder = PathBuf::from(std::env::var("TCURSOR_SHEET").unwrap());
    let paths = ProjectPaths { folder };
    let bench = Bench {
        start: the_real_ones,
        ..Bench::of_user()
    };
    let doc = EditDoc::load(&paths.edit()).unwrap();
    for o in missing(&paths, &doc.objects) {
        let from = std::time::Instant::now();
        if let Err(e) = find(&bench, &paths, &o, &Watch::default()) {
            eprintln!("NOT {}: {e}", o.name);
            continue;
        }
        let mut film = ShapeFilm::open(&crate::objects::file(&paths, &o)).unwrap();
        let (secs, many) = (from.elapsed().as_secs_f32(), film.many());
        eprintln!("{}: {secs:.1} s, {many} shapes of {:?}", o.name, film.head);
        for k in 0..5 {
            let ms = o.start_ms + (o.end_ms - o.start_ms - 1) * k / 4;
            let seen = film.nth(ms).and_then(|n| film.picture(n));
            if let Some(Seen::Sheet(px)) = seen {
                let (w, h) = film.head.size;
                let name = format!("{}-{ms}-{w}x{h}.gray", o.id);
                std::fs::write(paths.folder.join(name), px).unwrap();
            }
        }
    }
}
