use super::ClipSpan;
use crate::edit::clip::Clip;
use crate::edit::model::Trim;
use crate::export::remap::TimeMap;

fn clip(id: &str, a: u32, b: u32) -> Clip {
    Clip {
        id: id.into(),
        src_in_ms: a,
        src_out_ms: b,
        transition_in_ms: 0,
    }
}

fn trim() -> Trim {
    Trim {
        in_ms: 500,
        out_ms: 9000,
    }
}

fn plain(clips: &[Clip]) -> TimeMap {
    TimeMap::build(&trim(), &[], &[], clips, 10_000)
}

#[test]
fn an_empty_clip_list_is_one_span_covering_the_whole_plan() {
    let m = crate::export::remap::tests::fixture();
    let plan = m.frame_plan(10);
    assert_eq!(plan.len(), 86);
    assert_eq!(
        m.clip_spans(10),
        vec![ClipSpan {
            clip: 0,
            plan_start: 0,
            plan_len: 86,
            first_k: 5,
            scene: false,
        }]
    );
}

#[test]
fn a_split_in_order_reproduces_the_unsplit_plan_exactly() {
    let whole = plain(&[]).frame_plan(10);
    assert_eq!(whole, (5..=90).collect::<Vec<u64>>());
    let aligned = plain(&[clip("cl0", 500, 4000), clip("cl1", 4000, 9000)]);
    assert_eq!(aligned.frame_plan(10), whole, "a split on a frame boundary");
    let off = plain(&[clip("cl0", 500, 4050), clip("cl1", 4050, 9000)]);
    assert_eq!(off.frame_plan(10), whole, "a split between two frames");
    assert_eq!(
        aligned.clip_spans(10),
        vec![
            ClipSpan {
                clip: 0,
                plan_start: 0,
                plan_len: 35,
                first_k: 5,
                scene: false,
            },
            ClipSpan {
                clip: 1,
                plan_start: 35,
                plan_len: 51,
                first_k: 40,
                scene: false,
            },
        ]
    );
    assert_eq!(
        off.clip_spans(10),
        vec![
            ClipSpan {
                clip: 0,
                plan_start: 0,
                plan_len: 36,
                first_k: 5,
                scene: false,
            },
            ClipSpan {
                clip: 1,
                plan_start: 36,
                plan_len: 50,
                first_k: 41,
                scene: false,
            },
        ]
    );
}

#[test]
fn a_reorder_keeps_the_frame_count_and_moves_the_splice_frame() {
    let m = plain(&[clip("cl0", 4000, 9000), clip("cl1", 500, 4000)]);
    let plan = m.frame_plan(10);
    assert_eq!(plan.len(), 86, "the same count as the unsplit plan");
    assert_eq!(plan.first().copied(), Some(40));
    assert_eq!(
        plan.last().copied(),
        Some(40),
        "the last clip floors its end"
    );
    assert!(
        !plan.contains(&90),
        "the recording's final frame is not shown"
    );
    assert_eq!(
        m.clip_spans(10),
        vec![
            ClipSpan {
                clip: 0,
                plan_start: 0,
                plan_len: 50,
                first_k: 40,
                scene: false,
            },
            ClipSpan {
                clip: 1,
                plan_start: 50,
                plan_len: 36,
                first_k: 5,
                scene: false,
            },
        ]
    );
}

#[test]
fn the_clips_fixtures_spans_line_up_with_its_plan() {
    let m = crate::export::remap::clips_tests::clips_fixture();
    assert_eq!(m.frame_plan(10).len(), 71);
    assert_eq!(
        m.clip_spans(10),
        vec![
            ClipSpan {
                clip: 0,
                plan_start: 0,
                plan_len: 50,
                first_k: 60,
                scene: false,
            },
            ClipSpan {
                clip: 1,
                plan_start: 50,
                plan_len: 21,
                first_k: 5,
                scene: false,
            },
        ]
    );
    assert_eq!(
        m.plan_boundaries(10),
        vec![50, 55],
        "a clip join AND a cut join; only the first needs a decoder"
    );
}

#[test]
fn a_clip_that_contributes_no_frames_gets_no_span() {
    let m = TimeMap::build(
        &trim(),
        &[],
        &[],
        &[clip("cl0", 2000, 5000), clip("cl1", 500, 501)],
        10_000,
    );
    let spans = m.clip_spans(60);
    assert_eq!(spans.len(), 2, "at 60 fps both clips still land a frame");
    let coarse = m.clip_spans(3);
    assert_eq!(
        coarse.len(),
        1,
        "at 3 fps the one-millisecond clip has none"
    );
    assert_eq!(coarse[0].clip, 0);
    assert_eq!(coarse[0].plan_start, 0);
}

#[test]
fn the_spans_partition_the_plan() {
    for m in [
        crate::export::remap::tests::fixture(),
        crate::export::remap::clips_tests::clips_fixture(),
        plain(&[clip("cl0", 4000, 9000), clip("cl1", 500, 4000)]),
    ] {
        for fps in [10u64, 24, 30, 60] {
            let plan = m.frame_plan(fps);
            let spans = m.clip_spans(fps);
            let mut at = 0usize;
            for s in &spans {
                assert_eq!(s.plan_start, at, "fps {fps}");
                assert_eq!(plan[s.plan_start], s.first_k, "fps {fps}");
                at += s.plan_len;
            }
            assert_eq!(at, plan.len(), "fps {fps}");
        }
    }
}

#[test]
fn without_moved_clips_a_block_lands_in_one_piece_between_its_two_ends() {
    let m = crate::export::remap::tests::fixture();
    for s in (0..10_000).step_by(170) {
        for e in (s + 10..=10_000).step_by(230) {
            let (a, b) = (m.out_of(s), m.out_of(e));
            let want: Vec<(u32, u32)> = (a < b).then_some((a, b)).into_iter().collect();
            assert_eq!(m.out_spans(s, e), want, "{s}..{e}");
        }
    }
}

#[test]
fn a_block_over_a_moved_clip_shows_wherever_its_moments_play() {
    let m = plain(&[clip("cl1", 6000, 9000), clip("cl0", 500, 6000)]);
    assert_eq!(m.out_spans(6000, 9000), vec![(0, 3000)]);
    assert_eq!(
        m.out_spans(500, 9000),
        vec![(0, 8500)],
        "all of it, still one piece"
    );
    assert_eq!(m.out_spans(5000, 7000), vec![(0, 1000), (7500, 8500)]);
    assert_eq!(m.out_spans(0, 500), vec![], "outside every clip");
}

// What is shown at a moment of the finished video, against the clock that sound and effects follow.
#[test]
fn slow_and_fast_parts_do_not_push_the_picture_off_the_clock() {
    let speed = |id: &str, start_ms, end_ms, factor| crate::edit::model::Speed {
        id: id.into(),
        start_ms,
        end_ms,
        factor,
    };
    let speeds = [
        speed("a", 0, 750, 0.25),
        speed("b", 750, 1_900, 0.6),
        speed("c", 3_800, 4_500, 2.0),
        speed("d", 7_100, 9_300, 1.7),
        speed("e", 9_800, 11_200, 0.33),
    ];
    let m = TimeMap::build(&Default::default(), &[], &speeds, &[], 26_000);
    for fps in [30u64, 60] {
        let plan = m.frame_plan(fps);
        for (j, k) in plan.iter().enumerate() {
            let want = m.clip_of((j as u64 * 1_000 / fps) as u32) as f64;
            let shown = *k as f64 * 1_000.0 / fps as f64;
            assert!(
                (shown - want).abs() <= 2_500.0 / fps as f64,
                "{j}: {shown} {want}"
            );
        }
        let spans = m.clip_spans(fps);
        assert_eq!(spans.iter().map(|s| s.plan_len).sum::<usize>(), plan.len());
    }
}
