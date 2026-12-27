use super::*;
use crate::events::model::EventLog;
use crate::platform::mock::{platform, MOVE};
use crate::session::record::emit::TakeHooks;
use crate::session::record::keep::claim::Claim;
use crate::session::record::recorder::{start_take, Recorder, TakeSpec};

// After a slow save the keeper rests fifty times as long as the save took: long, on a busy disk.
fn until(what: &str, done: impl Fn() -> bool) {
    let from = Instant::now();
    while !done() {
        assert!(from.elapsed() < Duration::from_secs(90), "never: {what}");
        std::thread::sleep(Duration::from_millis(5));
    }
}

#[test]
fn a_running_take_is_on_the_disk_before_it_is_stopped() {
    let base = std::env::temp_dir().join("tcursor-keeper");
    let _ = std::fs::remove_dir_all(&base);
    let (platform, _) = platform();
    let recorder = Recorder::default();
    let spec = TakeSpec {
        base: base.clone(),
        project_name: "take".into(),
        mic_id: None,
        target_id: None,
        system_audio: false,
        game_mode: false,
    };
    let folder = start_take(spec, TakeHooks::silent(), &platform, &recorder).unwrap();
    let paths = ProjectPaths {
        folder: PathBuf::from(folder),
    };
    let keeper = Keeper::start(recorder.inner.clone(), Duration::from_millis(5)).unwrap();
    until("the take was saved", || paths.manifest().is_file());
    let log = EventLog::load(&paths.events()).unwrap();
    assert_eq!(log.events, [MOVE]);
    assert_eq!(SyncLog::load(&paths.sync()).unwrap().frames, [0]);
    assert!(paths.cursor_layer().is_file());
    assert!(
        Claim::abandoned(&paths.folder).is_none(),
        "a running take looks abandoned"
    );

    // What a crash leaves: nobody stops the take, its program is simply gone.
    let gone = recorder.inner.lock().unwrap().take();
    drop(gone);
    until("the keeper noticed", || keeper.thread.is_finished());
    assert!(Claim::abandoned(&paths.folder).is_some());
    let _ = std::fs::remove_dir_all(&base);
}
