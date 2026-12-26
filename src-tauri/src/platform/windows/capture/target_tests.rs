use super::*;
use windows_capture::window::Window;

#[test]
fn test_enum_targets() {
    let targets = list_targets();
    println!("--- TARGETS ({}) ---", targets.len());
    for t in &targets {
        println!("  [{:?}] {} ({})", t.kind, t.label, t.id);
    }

    if let Ok(m) = monitor_at(0).ok_or(()) {
        println!(
            "Monitor 0 ok: {}x{}",
            m.width().unwrap_or(0),
            m.height().unwrap_or(0)
        );
    }

    if let Some(TargetId::Window(handle)) = targets
        .iter()
        .map(|t| t.id)
        .find(|id| matches!(id, TargetId::Window(_)))
    {
        let w = Window::from_raw_hwnd(handle as usize as *mut std::ffi::c_void);
        println!("Window from_raw_hwnd ok: title={:?}", w.title());
    }
}

#[test]
fn every_listed_display_is_the_one_that_gets_recorded() {
    let monitors = Monitor::enumerate().unwrap_or_default();
    for t in list_targets() {
        let TargetId::Display(i) = t.id else {
            continue;
        };
        if monitors.is_empty() {
            return;
        }
        let b = display_bounds(i).unwrap_or_else(|| panic!("{} resolves to nothing", t.label));
        assert!(
            t.label.contains(&format!("({}x{}", b.w, b.h)),
            "{} would record a {}x{} display",
            t.label,
            b.w,
            b.h
        );
    }
}

#[test]
fn the_primary_display_is_always_listed_first() {
    assert_eq!(
        primary_first(vec!['a', 'b', 'c'], Some('c')),
        ['c', 'a', 'b']
    );
    assert_eq!(primary_first(vec!['a', 'b'], Some('a')), ['a', 'b']);
    assert_eq!(primary_first(vec!['a', 'b'], None), ['a', 'b']);
}

#[test]
fn a_closed_window_or_unplugged_display_does_not_exist() {
    assert!(!exists(Some("window:0x1")));
    assert!(!exists(Some("display:99")));
    assert!(exists(None));
}
