use crate::make::clean::Pixels;
use crate::make::fetch::{self, Pack};
use crate::make::setup::Bench;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::Duration;

// A place of its own for one test, gone afterwards.
pub struct Place(pub Bench, PathBuf);

impl Place {
    pub fn new(name: &str) -> Self {
        let root = std::env::temp_dir().join(format!("tcursor-make-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let bench = Bench {
            own: root.join("own"),
            shelf: root.join("assets"),
            takes: root.join("takes"),
        };
        std::fs::create_dir_all(&bench.takes).unwrap();
        std::fs::create_dir_all(&bench.shelf).unwrap();
        crate::shelf::also(&root);
        Self(bench, root)
    }

    // Everything is there: weights of the right length that hold nothing, and programs that run the test
    // below instead of a model.
    pub fn with(self, pack: &Pack) -> Self {
        let folder = self.0.folder();
        for f in pack.files {
            let to = folder.join(f.to);
            if f.zip() {
                let dir = to.join("bin");
                std::fs::create_dir_all(&dir).unwrap();
                std::fs::write(to.join("from.txt"), f.sha256).unwrap();
                let name = match f.to {
                    fetch::SD => "sd-cli",
                    fetch::VISION => "vision-cli",
                    _ => "trellis-cli",
                };
                let own = std::env::current_exe().unwrap();
                let line = format!(
                    "@\"{}\" --ignored --exact --nocapture --test-threads=1 make::fake::program -- {name} %*\r\n@exit /b %errorlevel%\r\n",
                    own.display()
                );
                std::fs::write(dir.join(format!("{name}.cmd")), line).unwrap();
            } else {
                std::fs::create_dir_all(to.parent().unwrap()).unwrap();
                sparse(&to, f.bytes);
            }
        }
        self
    }
}

// So long, and without taking room on the disk.
fn sparse(file: &Path, bytes: u64) {
    drop(std::fs::File::create(file).unwrap());
    let set = crate::process::proc::ffcmd("fsutil")
        .args(["sparse", "setflag"])
        .arg(file)
        .stdout(std::process::Stdio::null())
        .status();
    assert!(set.is_ok_and(|s| s.success()));
    let made = std::fs::OpenOptions::new().write(true).open(file).unwrap();
    made.set_len(bytes).unwrap();
}

impl Drop for Place {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.1);
    }
}

// What a fake painter answers: a red ball with a hole on a ground like the one that is asked for.
pub fn ball(w: usize, h: usize, seed: u32) -> Pixels {
    let (cx, cy) = (w as f32 / 2.0, h as f32 / 2.0);
    let r = w.min(h) as f32 * 0.3;
    Pixels::new(w, h, |x, y| {
        let far = (x as f32 + 0.5 - cx).hypot(y as f32 + 0.5 - cy);
        let a = (r - far + 0.5).clamp(0.0, 1.0) * (far - r * 0.35 + 0.5).clamp(0.0, 1.0);
        let light = 232.0 - 14.0 * (y as f32 / h as f32);
        let own = [200.0, 30.0 + (seed % 50) as f32, 40.0];
        let mix = |k: usize| (own[k] * a + light * (1.0 - a)).round() as u8;
        [mix(0), mix(1), mix(2), 255]
    })
}

fn said(line: &str) {
    let mut out = std::io::stdout();
    let _ = out.write_all(line.as_bytes());
    let _ = out.flush();
}

// INVARIANT: takes only what the real program takes, so a wrong name of an option fails here too.
fn options(args: &[String], pairs: &[&str], flags: &[&str]) -> Vec<(String, String)> {
    let (mut out, mut at) = (Vec::new(), 0);
    while at < args.len() {
        let name = args[at].as_str();
        if flags.contains(&name) {
            out.push((name.into(), String::new()));
            at += 1;
        } else if pairs.contains(&name) && at + 1 < args.len() {
            out.push((name.into(), args[at + 1].clone()));
            at += 2;
        } else {
            eprintln!("[E] error: unknown argument: {name}");
            std::process::exit(1);
        }
    }
    out
}

fn sd(args: &[String]) {
    let pairs = [
        "--diffusion-model",
        "--vae",
        "--llm",
        "--prompt-file",
        "-W",
        "-H",
        "--steps",
        "--cfg-scale",
        "--sampling-method",
        "-s",
        "-r",
        "-o",
    ];
    let flags = [
        "--circular",
        "--offload-to-cpu",
        "--vae-tiling",
        "--disable-image-metadata",
    ];
    let all = options(args, &pairs, &flags);
    let one = |n: &str| all.iter().find(|(k, _)| k == n).map(|(_, v)| v.clone());
    let need = |n: &str| one(n).unwrap_or_else(|| panic!("{n} is missing"));
    for file in ["--diffusion-model", "--vae", "--llm"] {
        assert!(Path::new(&need(file)).is_file(), "{file}");
    }
    let words = std::fs::read_to_string(need("--prompt-file")).unwrap();
    let small = one("--offload-to-cpu").is_some() && one("--vae-tiling").is_some();
    let bar = |c: char, n: u32, of: u32| {
        let full: String = (0..n * 20 / of).map(|_| c).collect();
        said(&format!("\r  |{full:<20}| {n}/{of} - 0.01s/it\x1b[K"));
    };
    said("[I] loading model\n");
    (1..=10).for_each(|n| bar('#', n * 100, 1000));
    said("\n");
    if words.contains("NOMEM") && !small {
        eprintln!("[E] ggml_vulkan: Device memory allocation failed: ErrorOutOfDeviceMemory");
        std::process::exit(1);
    }
    if words.contains("FAIL") {
        eprintln!("[E] error: the weights are broken");
        std::process::exit(1);
    }
    for n in 1..=4 {
        if words.contains("SLOW") {
            std::thread::sleep(Duration::from_secs(20));
        }
        bar('=', n, 4);
    }
    said("\n");
    let (w, h) = (need("-W").parse().unwrap(), need("-H").parse().unwrap());
    let likes = all.iter().filter(|(k, _)| k == "-r");
    let likes = likes.inspect(|(_, f)| assert!(Pixels::read(&std::fs::read(f).unwrap()).is_some()));
    let seed: u32 = need("-s").parse().unwrap();
    let p = ball(w, h, seed + likes.count() as u32);
    let to = need("-o");
    std::fs::write(&to, p.png()).unwrap();
    // What it was asked for, for the test to look at.
    std::fs::write(
        std::env::temp_dir().join(format!("tcursor-asked-{seed}.txt")),
        format!("{words}\n{args:?}"),
    )
    .unwrap();
    said(&format!("[I] save result image 0 to '{to}' (success)\n"));
}

// A cut that is easily told from our own: the ball comes out blue.
fn vision(args: &[String]) {
    assert_eq!(args[0], "birefnet");
    let all = options(&args[1..], &["-m", "-i", "-o", "--composite"], &[]);
    let one = |n: &str| all.iter().find(|(k, _)| k == n).unwrap().1.clone();
    assert!(Path::new(&one("-m")).is_file());
    let p = Pixels::read(&std::fs::read(one("-i")).unwrap()).unwrap();
    let out = Pixels::new(p.w, p.h, |x, y| {
        let c = p.at(x, y);
        [
            20,
            60,
            200,
            if c[0] > c[2].saturating_add(60) {
                255
            } else {
                0
            },
        ]
    });
    std::fs::write(one("-o"), out.png()).unwrap();
    std::fs::write(one("--composite"), out.png()).unwrap();
}

// The smallest GLB there is: one triangle.
pub fn triangle() -> Vec<u8> {
    let points: [f32; 9] = [0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.5, 0.0];
    let body: Vec<u8> = points.iter().flat_map(|v| v.to_le_bytes()).collect();
    let mut text = serde_json::json!({
        "asset": {"version": "2.0", "generator": "fake"},
        "scene": 0, "scenes": [{"nodes": [0]}], "nodes": [{"mesh": 0, "name": "thing"}],
        "meshes": [{"primitives": [{"attributes": {"POSITION": 0}}]}],
        "accessors": [{"bufferView": 0, "componentType": 5126, "count": 3, "type": "VEC3",
            "min": [0, 0, 0], "max": [1, 1.5, 0]}],
        "bufferViews": [{"buffer": 0, "byteLength": body.len()}],
        "buffers": [{"byteLength": body.len()}]
    })
    .to_string();
    while text.len() % 4 > 0 {
        text.push(' ');
    }
    let len = |n: usize| (n as u32).to_le_bytes();
    let whole = 12 + 8 + text.len() + 8 + body.len();
    let parts: [&[u8]; 9] = [
        b"glTF",
        &len(2),
        &len(whole),
        &len(text.len()),
        b"JSON",
        text.as_bytes(),
        &len(body.len()),
        b"BIN\0",
        &body,
    ];
    parts.concat()
}

fn trellis(args: &[String]) {
    let pairs = ["--image", "--output", "--models", "--res", "--seed"];
    let all = options(args, &pairs, &["--require-gpu"]);
    let one = |n: &str| all.iter().find(|(k, _)| k == n).unwrap().1.clone();
    assert_eq!(one("--res"), "512");
    for name in [
        "dinov3",
        "ss_flow",
        "ss_dec",
        "shape_flow_512",
        "shape_dec",
        "tex_flow_512",
        "tex_dec",
    ] {
        assert!(Path::new(&one("--models"))
            .join(format!("{name}.gguf"))
            .is_file());
    }
    let from = Pixels::read(&std::fs::read(one("--image")).unwrap()).unwrap();
    assert!(from.open(), "it has no background program of its own");
    said("[1/6] preprocess\n[2/6] DINOv3 conditioning\n[3/6] sparse-structure flow + decode\n");
    said("[4/7] shape SLAT flow (512)\n[5/7] FlexiDualGrid shape decode\n");
    said("[6/7] texture SLAT flow + PBR decode\n[7/7] write\n");
    std::fs::write(one("--output"), triangle()).unwrap();
    said("done in 0.1 s\n");
}

// Not a test. It is what the .cmd files above start.
#[test]
#[ignore]
fn program() {
    let args: Vec<String> = std::env::args().collect();
    let at = args
        .iter()
        .position(|a| a == "--")
        .expect("only for the fake engines");
    let own = &args[at + 1..];
    match own[0].as_str() {
        "sd-cli" => sd(&own[1..]),
        "vision-cli" => vision(&own[1..]),
        _ => trellis(&own[1..]),
    }
}
