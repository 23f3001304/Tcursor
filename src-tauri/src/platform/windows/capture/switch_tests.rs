use super::gpu::rig::{Rig, RED};
use super::*;

#[test]
fn picking_a_closed_window_leaves_the_live_capture_running() {
    let Some(mut rig) = Rig::new("dead-window") else {
        return;
    };
    rig.show(0, (640, 360), RED).unwrap();
    let cfg = VideoStart {
        legacy: false,
        clock: rig.clock.clone(),
        stop: Arc::new(AtomicBool::new(false)),
        paused: rig.paused.clone(),
        totals: rig.totals.clone(),
        ended: Arc::new(|_| {}),
        fps: 60,
        with_cursor: false,
        on_size: None,
    };
    let mut sink = VideoSink::Gpu(rig.recorder());
    assert!(sink.switch(cfg, "window:0x1").is_err());
    assert!(
        matches!(sink, VideoSink::Gpu(_)),
        "the running capture was torn down for a window that no longer exists"
    );
}
