use crate::make::packs;
use crate::make::setup::Bench;
use crate::packs::Pack;
use std::path::{Path, PathBuf};

mod programs;

pub use programs::{ball, triangle};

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
        crate::make::voice::keep::also(bench.voices());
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
                    packs::SD => "sd-cli",
                    packs::VISION => "vision-cli",
                    packs::AUDIO => "audiocpp_cli",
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
        "sd-cli" => programs::sd(&own[1..]),
        "vision-cli" => programs::vision(&own[1..]),
        "audiocpp_cli" => programs::audio(&own[1..]),
        _ => programs::trellis(&own[1..]),
    }
}
