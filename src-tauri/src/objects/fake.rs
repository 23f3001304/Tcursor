use super::eyes::{serve::serve, Ask, Eyes, Program, Told};
use super::find::Mask;
use super::job::Bench;
use crate::edit::object::{Kind, Object};
use crate::packs::Pack;
use crate::process::proc::ffcmd;
use crate::session::paths::ProjectPaths;
use crate::session::sync::SyncLog;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

pub const W: usize = 320;
pub const H: usize = 180;
pub const FPS: usize = 30;
// Half as wide as the ball.
pub const R: f32 = 26.0;

static NOTHING: Pack = Pack {
    key: "test",
    files: &[],
    needs: &[],
};

// A place of its own for one test, gone afterwards.
pub struct Place(pub Bench, pub ProjectPaths, PathBuf);

impl Place {
    pub fn new(name: &str) -> Self {
        let root = std::env::temp_dir().join(format!("tcursor-find-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let paths = ProjectPaths {
            folder: root.join("take"),
        };
        paths.ensure().unwrap();
        let bench = Bench {
            own: root.join("own"),
            models: root.join("own").join("models"),
            takes: root.join("takes"),
            pack: &NOTHING,
            start: program_of_the_test,
        };
        Self(bench, paths, root)
    }

    // A recording of so many pictures of a red ball on grey stripes. `at` is its middle, or nothing while it is not
    // there. None without ffmpeg.
    pub fn with(self, many: usize, at: impl Fn(usize) -> Option<(f32, f32)>) -> Option<Self> {
        self.drawn(many, |i| ball(at(i)))
    }

    pub fn drawn(self, many: usize, draw: impl Fn(usize) -> Vec<u8>) -> Option<Self> {
        let size = format!("{W}x{H}");
        let made = ffcmd("ffmpeg")
            .args(["-v", "error", "-y", "-f", "rawvideo", "-pix_fmt", "rgb24"])
            .args(["-s", &size, "-r", &FPS.to_string(), "-i", "-"])
            .args(["-c:v", "libx264", "-qp", "4", "-pix_fmt", "yuv444p"])
            .arg(self.1.video())
            .stdin(Stdio::piped())
            .spawn();
        let Ok(mut to) = made else {
            eprintln!("SKIPPED: no ffmpeg on PATH");
            return None;
        };
        let mut pipe = to.stdin.take().unwrap();
        for i in 0..many {
            pipe.write_all(&draw(i)).unwrap();
        }
        drop(pipe);
        assert!(to.wait().unwrap().success());
        let events = r#"{"started_unix_ms":0,"screen":{"w":320,"h":180,"origin_x":0,"origin_y":0},
            "events":[]}"#;
        std::fs::write(self.1.events(), events).unwrap();
        let frames = vec![0, (many * 1000 / FPS) as u64];
        let sync = SyncLog {
            frames,
            ..SyncLog::default()
        };
        sync.save(&self.1.sync()).unwrap();
        Some(self)
    }
}

impl Drop for Place {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.2);
    }
}

pub fn ball(at: Option<(f32, f32)>) -> Vec<u8> {
    let one = |i: usize| {
        let (x, y) = ((i % W) as f32 + 0.5, (i / W) as f32 + 0.5);
        let stripe = if (i % W) / 8 % 2 == 0 { 96.0 } else { 136.0 };
        let far = at.map_or(f32::MAX, |(cx, cy)| (x - cx).hypot(y - cy));
        let a = (R - far + 0.5).clamp(0.0, 1.0);
        [220.0, 40.0, 40.0].map(|v: f32| (v * a + stripe * (1.0 - a)).round() as u8)
    };
    (0..W * H).flat_map(one).collect()
}

// Somebody has clicked on the ball.
pub fn thing(at: (f32, f32), at_ms: u32, end_ms: u32) -> Object {
    Object {
        id: "o1".into(),
        name: "Ball".into(),
        kind: Kind::Thing,
        at_ms,
        points: vec![[at.0 / W as f32, at.1 / H as f32, 1.0]],
        end_ms,
        ..Object::default()
    }
}

// Finds whatever has the colour that was pointed at, on a sheet as coarse as that of a real model. At two
// places it breaks, as a real one may.
struct ByColour {
    ask: Ask,
    tone: Option<[u8; 3]>,
}

const COARSE: usize = 40;
pub const BREAKS: [f32; 3] = [0.0, 0.0, 1.0];
pub const ENDS: [f32; 3] = [1.0, 1.0, 1.0];

impl Eyes for ByColour {
    fn look(&mut self, rgb: &[u8], first: bool) -> Result<Told, String> {
        let (w, h) = (self.ask.size.0 as usize, self.ask.size.1 as usize);
        let px = |x: usize, y: usize| -> [u8; 3] {
            let i = (y.min(h - 1) * w + x.min(w - 1)) * 3;
            [rgb[i], rgb[i + 1], rgb[i + 2]]
        };
        // As ONNX Runtime does, in the middle of its work.
        println!("Info: a line of a library");
        unsafe { puts(c"Info: a line of a library in C".as_ptr()) };
        unsafe { fflush(std::ptr::null_mut()) };
        match self.ask.points[0] {
            BREAKS => return Err("It is broken.".into()),
            ENDS => std::process::exit(3),
            _ => {}
        }
        if first {
            let p = self.ask.points.first().ok_or("Nobody has pointed.")?;
            self.tone = Some(px((p[0] * w as f32) as usize, (p[1] * h as f32) as usize));
        }
        let tone = self.tone.ok_or("The first picture never came.")?;
        let same = |p: [u8; 3]| p.iter().zip(tone).all(|(a, b)| a.abs_diff(b) < 60);
        let rows = COARSE * h / w;
        let (cw, ch) = (w / COARSE, h / rows);
        let cell = |i: usize| {
            let (x, y) = (i % COARSE * cw, i / COARSE * ch);
            let all = (0..cw * ch).filter(|k| same(px(x + k % cw, y + k / cw)));
            (all.count() * 255 / (cw * ch)) as u8
        };
        let mask: Vec<u8> = (0..COARSE * rows).map(cell).collect();
        Ok(match mask.iter().any(|v| *v > 127) {
            true => Told::There(Mask {
                w: COARSE,
                h: rows,
                px: mask,
            }),
            false => Told::Nothing,
        })
    }
}

extern "C" {
    fn puts(line: *const std::ffi::c_char) -> i32;
    fn fflush(all: *mut std::ffi::c_void) -> i32;
}

fn program_of_the_test(_: &Path, ask: &Ask) -> Result<Program, String> {
    let mut c = Command::new(std::env::current_exe().unwrap());
    c.args(["--ignored", "--exact", "--nocapture", "--test-threads=1"]);
    c.arg("objects::fake::program");
    c.env("TCURSOR_FAKE_EYES", "1");
    Program::start(c, ask)
}

// Not a test: the program above, inside of this one.
#[test]
#[ignore]
fn program() {
    if std::env::var_os("TCURSOR_FAKE_EYES").is_none() {
        return;
    }
    let (from, to) = crate::platform::own_stdio().unwrap();
    let open = |ask: &Ask| -> Result<Box<dyn Eyes>, String> {
        Ok(Box::new(ByColour {
            ask: ask.clone(),
            tone: None,
        }))
    };
    serve(from, to, open).unwrap();
}
