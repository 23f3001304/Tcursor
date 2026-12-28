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
    let made = run(&Fake { part, ..FAKE }, "make it", &shelf, &Watch::default());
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
    let go = |f: Fake| run(&f, "make it", &shelf, &Watch::default()).unwrap_err();
    assert!(go(Fake {
        there: false,
        ..FAKE
    })
    .contains("not on this computer"));
    assert_eq!(go(Fake { busy: true, ..FAKE }), "Fake is open.");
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
        &shelf,
        &watch,
    )
    .unwrap_err();
    assert_eq!(e, crate::shoot::run::STOPPED);
    assert!(t.elapsed().as_secs() < 20);
    std::fs::remove_dir_all(shelf).unwrap();
}

#[test]
fn scripts_that_want_out_are_turned_down() {
    let blender = bridge("blender").unwrap();
    for bad in [
        "import subprocess",
        "import os\nos.system('dir')",
        "from socket import create_connection",
        "import urllib.request",
        "bpy.ops.wm.url_open(url='x')",
        "bpy.ops.wm.open_mainfile(filepath=p)",
        "bpy.context.preferences.system",
        "__import__('os')",
        "getattr(os, 'sys' + 'tem')('dir')",
        "open('C:/Users/me/a.txt')",
        "open(\"d:\\\\a.txt\")",
        "open('../a.txt')",
        "open(OUT + '/../a.txt')",
        "bpy.data.images.load('//server/a.png')",
        "x = 'https://example.com'",
        "",
    ] {
        assert!(allowed(blender, bad).is_err(), "{bad}");
    }
    for good in [
        "import bpy, os, math\nbpy.ops.wm.save_as_mainfile(filepath=os.path.join(OUT, 'a.blend'))",
        "for socket in node.inputs:\n    socket.default_value = 0.5",
        "group.interface.new_socket(name='Size', socket_type='NodeSocketFloat')",
        "bpy.context.scene.render.filepath = OUT + '/a.png'",
        "evaluated = obj.evaluated_get(depsgraph)",
    ] {
        allowed(blender, good).unwrap_or_else(|e| panic!("{good}: {e}"));
    }
    let after = bridge("after_effects").unwrap();
    for bad in [
        "system.callSystem('dir')",
        "var f = new File('a.txt')",
        "new Socket()",
        "$.evalFile(x)",
        "eval('1')",
        "app.open()",
    ] {
        assert!(allowed(after, bad).is_err(), "{bad}");
    }
    let good = "var c = app.project.items.addComp('TCursor', 1920, 1080, 1, 4, 30);\nfunction ease(p) { return p; }\nvar profile = 1;";
    allowed(after, good).unwrap();
}

// A tool, not a check: runs script.py of the folder it is given in the Blender of this computer, unseen.
#[test]
#[ignore]
fn run_the_given_script_in_blender() {
    let folder = PathBuf::from(std::env::var("TCURSOR_BLEND").expect("set TCURSOR_BLEND"));
    let script = std::fs::read_to_string(folder.join("script.py")).expect("script.py");
    let shelf = folder.join("shelf");
    std::fs::create_dir_all(&shelf).unwrap();
    let t = std::time::Instant::now();
    let made = run(
        bridge("blender").unwrap(),
        &script,
        &shelf,
        &Watch::default(),
    );
    eprintln!("{made:#?} in {:.1} s", t.elapsed().as_secs_f32());
}
