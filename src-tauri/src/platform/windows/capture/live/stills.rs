use std::sync::mpsc::{channel, RecvTimeoutError, Sender};
use std::time::Duration;

use super::super::{picture, target};
use super::Changes;
use crate::ports::capture::TargetId;

// The second best: a still over and over, until this is dropped.
// INVARIANT: the drop does not wait for the thread. Drawing a window waits for that window's own
// program, for ever if it hangs.
pub(super) struct Stills {
    _stop: Sender<()>,
}

// A window has to draw itself for every still, so it is asked less often than a display.
fn beat(target: &TargetId) -> Duration {
    match target {
        TargetId::Window(_) => Duration::from_millis(500),
        _ => Duration::from_millis(100),
    }
}

pub(super) fn start(target: TargetId, max_w: u32, mut to: Changes) -> Stills {
    let (stop, stopped) = channel();
    std::thread::spawn(move || loop {
        if !target::exists(target.as_arg().as_deref()) {
            return to.over();
        }
        to.put(picture::of(&target, max_w));
        if stopped.recv_timeout(beat(&target)) != Err(RecvTimeoutError::Timeout) {
            return;
        }
    });
    Stills { _stop: stop }
}
