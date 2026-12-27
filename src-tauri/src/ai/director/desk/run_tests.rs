use super::*;
use crate::ai::director::fixture::workspace;
use crate::ai::director::tools::{run as use_tool, tool};
use crate::ai::error::AiErrorKind;
use crate::edit::ops::api::EditOp;
use crate::ports::secrets::{fake::FakeSecrets, Secret};
use serde_json::json;
use std::sync::atomic::Ordering;

struct Scripted(Result<(), AiError>, usize);

impl Driver for Scripted {
    fn direct(&self, job: &mut Job) -> Result<(), AiError> {
        for i in 0..self.1 {
            let zoom = json!({"do": "zoom", "from": 4 + 6 * i, "to": 8 + 6 * i, "scale": 2, "follow": true});
            let given = json!({"why": format!("Step {i}"), "ops": [zoom]});
            use_tool(tool("apply").unwrap(), job.ws, &given);
        }
        self.0.clone()
    }
}

fn direct_with(d: Scripted) -> Result<Plan, AiError> {
    let (mut ws, _) = workspace();
    let stop = AtomicBool::new(false);
    direct(&d, &mut ws, &AiAsk::default(), &|_| {}, &stop)
}

#[test]
fn what_was_ready_when_it_broke_off_is_still_offered() {
    let plan = direct_with(Scripted(Err(AiError::busy()), 2)).unwrap();
    assert_eq!(plan.steps.len(), 2);
    assert!(plan.note.ends_with("These steps were ready."));
    let nothing = direct_with(Scripted(Err(AiError::busy()), 0));
    assert_eq!(nothing, Err(AiError::busy()));
}

#[test]
fn nothing_starts_before_the_user_agreed_and_gave_a_key() {
    let (secrets, mut c) = (FakeSecrets::default(), Choice::default());
    let p = ProjectPaths { folder: "x".into() };
    let refused = |c: &Choice, s: &FakeSecrets| driver(c, s, &p).err();
    secrets.put(KEY_NAME, &Secret::new("k").unwrap()).unwrap();
    assert_eq!(refused(&c, &secrets), Some(AiError::not_agreed()));
    c.agreed = true;
    assert_eq!(refused(&c, &secrets), None);
    secrets.forget(KEY_NAME).unwrap();
    assert_eq!(refused(&c, &secrets).unwrap().kind, AiErrorKind::Key);
}

fn project(tag: &str) -> ProjectPaths {
    let folder = std::env::temp_dir().join(format!("tcursor-keep-{tag}-{}", std::process::id()));
    std::fs::create_dir_all(&folder).unwrap();
    let p = ProjectPaths { folder };
    let mut doc = workspace().0.draft;
    doc.trim.out_ms = 30_000;
    doc.save(&p.edit()).unwrap();
    p
}

#[test]
fn keeping_a_plan_changes_the_saved_edit_once_and_clears_the_waiting_one() {
    let p = project("once");
    let plan = direct_with(Scripted(Ok(()), 2)).unwrap();
    super::super::waiting::put(&p, &plan).unwrap();
    let theirs = EditOp::AddCut {
        start_ms: 20_000,
        end_ms: 25_000,
    };
    crate::edit::commands::apply_saved(&p.folder.to_string_lossy(), theirs).unwrap();
    let kept = keep(&p, &plan, &["s1".to_string()]).unwrap();
    assert_eq!((kept.doc.zooms.len(), kept.doc.cuts.len()), (1, 1));
    assert!(kept.lost.is_empty());
    let saved = crate::edit::seed::read_edit(&p).unwrap().unwrap();
    assert_eq!(saved, kept.doc);
    assert!(super::super::waiting::get(&p).is_none());
    let _ = std::fs::remove_dir_all(&p.folder);
}

#[test]
fn a_stop_flag_reaches_the_driver() {
    struct Watch;
    impl Driver for Watch {
        fn direct(&self, job: &mut Job) -> Result<(), AiError> {
            assert!(job.stopped());
            Err(AiError::stopped())
        }
    }
    let (mut ws, _) = workspace();
    let stop = AtomicBool::new(false);
    stop.store(true, Ordering::Relaxed);
    let e = direct(&Watch, &mut ws, &AiAsk::default(), &|_| {}, &stop).unwrap_err();
    assert_eq!(e.kind, AiErrorKind::Stopped);
}
