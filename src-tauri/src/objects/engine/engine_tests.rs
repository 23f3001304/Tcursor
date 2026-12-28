use super::person::middle;
use super::planes;
use crate::edit::model::EditDoc;
use crate::objects::eyes::{Ask, Program};
use crate::objects::film::{Seen, ShapeFilm};
use crate::objects::job::{find, glimpse, missing, Bench};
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
        // First as somebody clicks on it, then through its whole time.
        let from = std::time::Instant::now();
        let o = match glimpse(&bench, &paths, &o, true, &Watch::default()) {
            Ok(g) => g.object,
            Err(e) => {
                eprintln!("NOT {}: {e}", o.name);
                continue;
            }
        };
        eprintln!("{}: a {:?} after {:?}", o.name, o.kind, from.elapsed());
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
            let name = |w, h, of| paths.folder.join(format!("{}-{ms}-{w}x{h}.{of}", o.id));
            let (w, h) = film.head.size;
            match seen {
                Some(Seen::Sheet(px)) => std::fs::write(name(w, h, "gray"), px).unwrap(),
                Some(Seen::Box(at)) => {
                    let at = format!("{at:?} round {}", o.round);
                    std::fs::write(name(w, h, "box"), at).unwrap();
                }
                _ => {}
            }
        }
    }
}
