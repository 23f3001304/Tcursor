use super::*;
use crate::edit::seed::load_or_seed;
use crate::process::proc::ffcmd;
use crate::session::sync::SyncLog;

// A black second and then a white one, as a whole project on disk.
fn project(name: &str) -> Option<ProjectPaths> {
    let paths = ProjectPaths {
        folder: std::env::temp_dir().join(format!("tcursor_eyes_{name}_{}", std::process::id())),
    };
    let _ = std::fs::remove_dir_all(&paths.folder);
    paths.ensure().unwrap();
    let made = ffcmd("ffmpeg")
        .args(["-v", "error", "-y", "-f", "lavfi", "-i"])
        .arg("color=c=black:s=320x180:r=30:d=2")
        .args(["-vf", "geq=lum='if(lt(T,1),16,235)':cb=128:cr=128"])
        .args(["-c:v", "libx264", "-qp", "0", "-pix_fmt", "yuv420p"])
        .arg(paths.video())
        .status();
    if !made.map(|s| s.success()).unwrap_or(false) {
        eprintln!("SKIPPED: no ffmpeg on PATH");
        return None;
    }
    let events = r#"{"started_unix_ms":0,"screen":{"w":320,"h":180,"origin_x":0,"origin_y":0},
        "events":[{"t":0,"kind":"move","x":160,"y":90,"button":null}]}"#;
    std::fs::write(paths.events(), events).unwrap();
    let sync = SyncLog {
        frames: vec![0, 2_000],
        ..Default::default()
    };
    sync.save(&paths.sync()).unwrap();
    Some(paths)
}

fn middle(f: &Frame) -> u8 {
    f.px[((f.h / 2 * f.w + f.w / 2) * 4 + 1) as usize]
}

#[test]
fn it_sees_the_recording_itself_at_any_moment() {
    let Some(paths) = project("recording") else {
        return;
    };
    let mut eyes = LiveEyes::new(&paths);
    let early = eyes.recording(300).unwrap();
    assert_eq!((early.w, early.h), (320, 180), "small films stay small");
    assert!(middle(&early) < 60);
    assert!(middle(&eyes.recording(1_500).unwrap()) > 180);
    assert!(eyes.recording(60_000).is_err());
    let _ = std::fs::remove_dir_all(&paths.folder);
}

#[test]
#[cfg(windows)]
fn it_sees_a_draft_that_was_never_saved() {
    let Some(paths) = project("draft") else {
        return;
    };
    let mut doc = load_or_seed(&paths);
    let saved = std::fs::read(paths.edit()).unwrap();
    let mut eyes = LiveEyes::new(&paths);
    assert!(middle(&eyes.draft(&doc, 300).unwrap()) < 60);
    doc.trim.in_ms = 1_100;
    assert!(middle(&eyes.draft(&doc, 300).unwrap()) > 180);
    doc.aspect = crate::export::types::Aspect::Vertical9x16;
    let upright = eyes.draft(&doc, 300).unwrap();
    assert!(upright.h > upright.w);
    assert_eq!(std::fs::read(paths.edit()).unwrap(), saved);
    let _ = std::fs::remove_dir_all(&paths.folder);
}

#[test]
#[cfg(windows)]
fn a_real_project_goes_through_the_tools_from_opening_to_plan() {
    use crate::ai::director::draft::workspace::Workspace;
    use crate::ai::director::tools::{run, tool};
    use serde_json::json;
    let Some(paths) = project("tools") else {
        return;
    };
    let mut w = Workspace::open(&paths).unwrap();
    let saved = std::fs::read(paths.edit()).unwrap();
    let mut ask = |name: &str, given| run(tool(name).unwrap(), &mut w, &given);
    assert!(ask("look_at_recording", json!({}))
        .text
        .contains("Length 2 s"));
    let title = json!({"do": "text", "from": 0, "to": 1.8, "text": "The new board"});
    let zoom = json!({"do": "zoom", "from": 0.2, "to": 1.8, "scale": 2, "at": [0.5, 0.5]});
    let edit = json!({"why": "A title", "ops": [title, zoom]});
    assert!(!ask("apply", edit).error);
    let seen = ask("see", json!({"moments": [0.5, 1, 1.5]}));
    assert!(!seen.error && seen.pictures.len() == 1, "{}", seen.text);
    let motion = ask(
        "see_motion",
        json!({"from": 0, "to": 1, "box": [0, 0, 0.5, 1]}),
    );
    assert!(!motion.error, "{}", motion.text);
    ask("finish", json!({"summary": "Done."}));
    assert_eq!(w.plan().steps[0].what, "1 zoom, \"The new board\"");
    assert_eq!(std::fs::read(paths.edit()).unwrap(), saved);
    let _ = std::fs::remove_dir_all(&paths.folder);
}
