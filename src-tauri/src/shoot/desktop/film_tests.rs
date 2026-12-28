use super::*;
use crate::platform::mock::{self, guard::RecentsGuard};
use crate::shoot::desktop::fake::{desk, Both};
use crate::shoot::desktop::window::YOURS;
use crate::shoot::eyes::Blind;
use crate::shoot::steps::Act;

fn record(d: &Both, name: &str) -> (PathBuf, Result<PathBuf, Stop>) {
    let recorder = Recorder::default();
    let spec = TakeSpec {
        base: std::env::temp_dir().join("tcursor-desktop-demo"),
        project_name: name.into(),
        mic_id: None,
        target_id: Some("window:0x1".into()),
        system_audio: false,
        game_mode: false,
    };
    let (platform, _) = mock::platform();
    let folder = start_take(spec, TakeHooks::silent(), &platform, &recorder).unwrap();
    let shot = Shot {
        steps: vec![Step::new(Act::Click, "Start", "")],
        ..Shot::default()
    };
    let played = play(d.window().unwrap(), &mut Blind, &shot, &Watch::default());
    let ended = end(&recorder, folder.clone().into(), played);
    assert!(!recorder.is_busy(), "the recorder has stopped");
    (folder.into(), ended)
}

#[test]
fn a_whole_demo_is_a_recording_like_any_other() {
    let _recents = RecentsGuard::hold();
    let (folder, ended) = record(&desk(), "whole");
    assert_eq!(ended.unwrap(), folder);
    for name in ["events.json", "sync.json", "project.tcursor"] {
        assert!(folder.join(name).is_file(), "{name}");
    }
    let _ = std::fs::remove_dir_all(folder);
}

#[test]
fn a_demo_the_person_ended_leaves_no_recording() {
    let _recents = RecentsGuard::hold();
    let d = desk();
    d.0.borrow_mut().then = Some((30, |d| d.pointer[1] += 90.0));
    let (folder, ended) = record(&d, "ended");
    assert_eq!(ended.unwrap_err().why, YOURS);
    assert!(!folder.exists());
}
