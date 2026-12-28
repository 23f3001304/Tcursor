use super::*;
use crate::shoot::run::Watch;
use std::sync::atomic::AtomicBool;
use std::sync::Arc;

// A program for tests: this test program itself, which plays the part the order names.
struct Fake {
    part: &'static str,
    busy: bool,
    there: bool,
}

const FAKE: Fake = Fake {
    part: "glb",
    busy: false,
    there: true,
};

impl Bridge for Fake {
    fn key(&self) -> &'static str {
        "fake"
    }

    fn name(&self) -> &'static str {
        "Fake"
    }

    fn find(&self) -> Option<PathBuf> {
        self.there.then(|| std::env::current_exe().unwrap())
    }

    fn busy(&self) -> Option<String> {
        self.busy.then(|| "Fake is open.".into())
    }

    fn ending(&self) -> &'static str {
        "txt"
    }

    fn frame(&self) -> &'static str {
        "frame"
    }

    fn refused(&self) -> &'static str {
        "shell"
    }

    fn orders(&self, program: &Path, folder: &Path) -> Vec<Command> {
        let mut c = Command::new(program);
        c.args(["--ignored", "--exact", "bridge::tests::play_the_program"]);
        c.env("TCURSOR_FAKE_RUN", folder)
            .env("TCURSOR_FAKE_PART", self.part);
        vec![c]
    }
}

// Not a test: what the stand-in does when it is started as a program.
#[test]
#[ignore]
fn play_the_program() {
    let Some(at) = std::env::var_os("TCURSOR_FAKE_RUN").map(PathBuf::from) else {
        return;
    };
    let say = |text: &str| std::fs::write(at.join("said.json"), text).unwrap();
    let dot = |p: PathBuf, c: [u8; 4]| {
        let mut e = png::Encoder::new(std::fs::File::create(p).unwrap(), 16, 16);
        e.set_color(png::ColorType::Rgba);
        e.write_header()
            .unwrap()
            .write_image_data(&c.repeat(256))
            .unwrap();
    };
    assert_eq!(
        std::fs::read_to_string(at.join("script.txt")).unwrap(),
        "make it"
    );
    match std::env::var("TCURSOR_FAKE_PART").unwrap().as_str() {
        "glb" => {
            dot(at.join("out/leaf.png"), [10, 200, 90, 255]);
            std::fs::write(at.join("out/notes.txt"), "no asset").unwrap();
            say(r#"{"ok":true,"said":"one leaf"}"#);
        }
        "film" => {
            std::fs::create_dir(at.join("out/spin")).unwrap();
            for i in 0..12u8 {
                dot(
                    at.join(format!("out/spin/{:04}.png", 100 + i)),
                    [i * 20, 90, 200, 128],
                );
            }
            say(r#"{"ok":true}"#);
        }
        "kit" => {
            for own in ["tc.py", "tc_shot.py", "tcursor.ttf", "in/label-1.png"] {
                assert!(at.join(own).is_file(), "{own}");
            }
            let told = std::fs::read_to_string(at.join("told.json")).unwrap();
            assert!(told.starts_with("{\"room\":"), "{told}");
            std::fs::write(at.join("now.txt"), "3 9").unwrap();
            dot(at.join("out/leaf.png"), [10, 200, 90, 255]);
            say(r#"{"ok":true,"said":"all there"}"#);
        }
        "wrong" => say(r#"{"ok":false,"why":"NameError: name 'x' is not defined","line":7}"#),
        "nothing" => say(r#"{"ok":true}"#),
        "long" => std::thread::sleep(std::time::Duration::from_secs(60)),
        _ => {}
    }
}

fn shelf(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("tcursor-bridge-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn play(part: &'static str) -> Result<Made, String> {
    let shelf = shelf(part);
    let made = run(
        &Fake { part, ..FAKE },
        "make it",
        &[],
        &shelf,
        &Watch::default(),
    );
    if let Ok(m) = &made {
        assert!(m.assets.iter().all(|id| shelf.join(id).is_dir()));
    }
    std::fs::remove_dir_all(shelf).unwrap();
    made
}

#[test]
fn what_a_script_makes_comes_to_the_shelf() {
    let m = play("glb").unwrap();
    assert_eq!((m.assets.len(), m.said.as_str()), (1, "one leaf"));
    assert!(m.assets[0].starts_with("leaf-"));
    let m = play("film").unwrap();
    assert!(
        m.assets[0].starts_with("spin-"),
        "pictures in a folder are a film: {m:?}"
    );
}

#[test]
fn what_goes_wrong_is_told_in_plain_words() {
    for (part, says) in [
        ("wrong", "in line 7: NameError"),
        ("nothing", "nothing came out"),
        ("silent", "without a word"),
    ] {
        let e = play(part).unwrap_err();
        assert!(e.contains(says), "{e}");
    }
    let shelf = shelf("none");
    let go = |f: Fake| run(&f, "make it", &[], &shelf, &Watch::default()).unwrap_err();
    assert!(go(Fake {
        there: false,
        ..FAKE
    })
    .contains("not on this computer"));
    assert_eq!(go(Fake { busy: true, ..FAKE }), "Fake is open.");
    std::fs::remove_dir_all(shelf).unwrap();
}

// A stand-in whose folder is looked into: the kit of Blender, and a picture that somebody asked for.
struct Kitted;

impl Bridge for Kitted {
    fn key(&self) -> &'static str {
        FAKE.key()
    }

    fn name(&self) -> &'static str {
        FAKE.name()
    }

    fn find(&self) -> Option<PathBuf> {
        FAKE.find()
    }

    fn ending(&self) -> &'static str {
        FAKE.ending()
    }

    fn frame(&self) -> &'static str {
        FAKE.frame()
    }

    fn kit(&self) -> &'static [(&'static str, &'static [u8])] {
        bridge("blender").unwrap().kit()
    }

    fn refused(&self) -> &'static str {
        FAKE.refused()
    }

    fn orders(&self, program: &Path, folder: &Path) -> Vec<Command> {
        Fake {
            part: "kit",
            ..FAKE
        }
        .orders(program, folder)
    }
}

#[test]
fn the_kit_and_the_pictures_lie_beside_the_script() {
    let shelf = shelf("kit");
    let given = shelf.join("given.bin");
    std::fs::write(&given, "a picture").unwrap();
    let with = [("label-1".to_string(), given)];
    let made = run(&Kitted, "make it", &with, &shelf, &Watch::default()).unwrap();
    assert_eq!(made.said, "all there");
    std::fs::remove_dir_all(shelf).unwrap();
}

#[test]
fn it_ends_at_once_when_it_is_stopped() {
    let stop = Arc::new(AtomicBool::new(false));
    let watch = Watch::new(|_| {}, stop.clone());
    std::thread::spawn(move || {
        std::thread::sleep(std::time::Duration::from_millis(700));
        stop.store(true, std::sync::atomic::Ordering::Relaxed);
    });
    let (shelf, t) = (shelf("stop"), std::time::Instant::now());
    let e = run(
        &Fake {
            part: "long",
            ..FAKE
        },
        "make it",
        &[],
        &shelf,
        &watch,
    )
    .unwrap_err();
    assert_eq!(e, crate::shoot::run::STOPPED);
    assert!(t.elapsed().as_secs() < 20);
    std::fs::remove_dir_all(shelf).unwrap();
}

// A tool, not a check: runs script.py of the folder it is given in the Blender of this computer, unseen.
#[test]
#[ignore]
fn run_the_given_script_in_blender() {
    let folder = PathBuf::from(std::env::var("TCURSOR_BLEND").expect("set TCURSOR_BLEND"));
    let script = std::fs::read_to_string(folder.join("script.py")).expect("script.py");
    let shelf = folder.join("shelf");
    std::fs::create_dir_all(&shelf).unwrap();
    let given = std::fs::read_dir(folder.join("with"))
        .into_iter()
        .flatten()
        .flatten();
    let with: Vec<(String, PathBuf)> = given
        .map(|f| f.path())
        .filter_map(|p| Some((p.file_stem()?.to_string_lossy().into_owned(), p)))
        .collect();
    let t = std::time::Instant::now();
    let made = run(
        bridge("blender").unwrap(),
        &script,
        &with,
        &shelf,
        &Watch::default(),
    );
    eprintln!("{made:#?} in {:.1} s", t.elapsed().as_secs_f32());
}
