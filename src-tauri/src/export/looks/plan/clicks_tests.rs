use super::*;

const AT: FramePoint = FramePoint { x: 5.0, y: 6.0 };

fn shown(plan: &[u64], breaks: &[usize], clicks: &[u32]) -> Vec<u32> {
    let clicks: Vec<_> = clicks.iter().map(|&ms| (ms, AT)).collect();
    let all = on_output(plan, breaks, 50, &clicks);
    all.iter().map(|c| c.out_ms).collect()
}

#[test]
fn a_click_shows_on_the_first_frame_that_has_it() {
    let plan: Vec<u64> = (0..100).collect();
    assert_eq!(shown(&plan, &[], &[0, 20, 21, 1980]), [0, 20, 40, 1980]);
    assert!(
        shown(&plan, &[], &[1981]).is_empty(),
        "after the last frame"
    );
}

#[test]
fn a_click_in_a_piece_that_was_cut_out_is_not_shown() {
    let plan: Vec<u64> = (0..10).chain(50..60).collect();
    assert_eq!(shown(&plan, &[10], &[100, 500, 1100]), [100, 300]);
}

#[test]
fn a_click_in_a_clip_that_is_used_twice_is_shown_twice() {
    let plan: Vec<u64> = (20..30).chain(20..30).collect();
    assert_eq!(shown(&plan, &[10], &[440]), [40, 240]);
}

#[test]
fn clips_in_another_order_keep_the_clicks_in_the_order_of_the_video() {
    let plan: Vec<u64> = (50..60).chain(0..10).collect();
    assert_eq!(shown(&plan, &[10], &[100, 1100]), [100, 300]);
}
