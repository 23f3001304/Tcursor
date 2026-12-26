use super::*;
use crate::events::model::{MouseEvent, ScreenInfo};
use crate::session::record::pause_totals::PauseTotals;

#[test]
fn paused_span_is_subtracted_before_reaching_the_collector() {
    let ledger = PauseTotals::new();
    ledger.pause(1000);
    ledger.resume(3000);

    let mut collector = EventCollector::new(0);
    let t = ledger.stamp(3100);
    collector.push(t, EventKind::Move, 5, 5, None);

    let events = collector.take();
    assert_eq!(events.len(), 1);
    assert_eq!(events[0].t, 1100);
}

fn source(target: TargetId, at: CaptureGeometry) -> Source {
    Source {
        target,
        at,
        canvas: ScreenInfo {
            w: 1920,
            h: 1080,
            origin_x: 0,
            origin_y: 0,
        },
        scaled: true,
    }
}

fn place(origin_x: i32, w: u32, h: u32) -> CaptureGeometry {
    CaptureGeometry {
        w,
        h,
        origin_x,
        origin_y: 0,
    }
}

fn listen(source: Source) -> std::sync::MutexGuard<'static, ()> {
    static ONE_AT_A_TIME: Mutex<()> = Mutex::new(());
    let turn = ONE_AT_A_TIME.lock().unwrap_or_else(|e| e.into_inner());
    *SINK.lock().unwrap() = Some(Sink {
        start: Instant::now(),
        collector: EventCollector::new(0),
        ledger: Arc::new(PauseTotals::new()),
        follow: Some(Follow::new(source)),
    });
    turn
}

fn heard() -> Vec<MouseEvent> {
    let sink = SINK.lock().unwrap().take();
    sink.map(|s| s.collector.take()).unwrap_or_default()
}

fn hook(kind: EventKind, x: i32, y: i32) {
    let mut g = SINK.lock().unwrap();
    stamp_push(g.as_mut().unwrap(), Heard::Hook, kind, (x, y), None);
}

#[test]
fn a_polled_position_on_a_switched_display_lands_on_the_recorded_one() {
    let _turn = listen(source(TargetId::Display(1), place(1920, 1280, 800)));
    push_polled_move(1920 + 640, 400, 1);
    push_polled_move(1920 + 640, 400, 1);
    let events = heard();
    assert_eq!(events.len(), 1, "a repeated poll was recorded twice");
    assert_eq!(events[0].kind, EventKind::Move);
    assert_eq!((events[0].x, events[0].y), (960, 540));
    push_polled_move(2, 2, 1);
    assert!(SINK.lock().unwrap().is_none());
}

#[test]
fn a_pointer_that_drags_the_recorded_window_stays_on_its_title_bar() {
    let window = TargetId::Window(7);
    let _turn = listen(source(window, place(0, 1920, 1080)));
    hook(EventKind::Down, 300, 10);
    for step in 1..=5 {
        let x = 300 + step * 20;
        hook(EventKind::Move, x, 10);
        push_seen(x, 10, Some((window, place(step * 20, 1920, 1080))));
    }
    hook(EventKind::Up, 400, 10);
    let events = heard();
    let (first, dragged) = events.split_first().unwrap();
    assert_eq!((first.kind, first.x), (EventKind::Down, 300));
    let shaken = dragged.iter().skip(1).any(|e| (e.x, e.y) != (300, 10));
    assert!(!shaken, "the pointer shook: {dragged:?}");
}

#[test]
fn a_position_of_the_window_recorded_before_a_switch_is_ignored() {
    let _turn = listen(source(TargetId::Window(8), place(0, 1920, 1080)));
    push_seen(
        500,
        500,
        Some((TargetId::Window(7), place(900, 1920, 1080))),
    );
    let events = heard();
    assert_eq!((events[0].x, events[0].y), (500, 500));
}
