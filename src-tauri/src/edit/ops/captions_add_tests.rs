use crate::edit::model::EditDoc;
use crate::edit::ops::api::{apply, EditOp};
use crate::export::fx::captiondraw;
use crate::settings::captions::CaptionAnim;

fn doc(spans: &[(u32, u32)]) -> EditDoc {
    let mut d = EditDoc {
        clip_ms: 10_000,
        ..Default::default()
    };
    for &(s, e) in spans {
        add(&mut d, s, e);
    }
    assert_eq!(d.captions.len(), spans.len());
    d
}

fn add(d: &mut EditDoc, start_ms: u32, end_ms: u32) {
    apply(
        d,
        EditOp::AddCaption {
            start_ms,
            end_ms,
            text: "typed by hand".into(),
        },
    );
}

fn spans(d: &EditDoc) -> Vec<(u32, u32)> {
    d.captions.iter().map(|c| (c.start_ms, c.end_ms)).collect()
}

#[test]
fn an_added_caption_lands_in_time_order_with_a_fresh_id_and_no_word_timings() {
    let mut d = doc(&[(1000, 2000), (5000, 6000)]);
    add(&mut d, 3000, 4000);
    assert_eq!(spans(&d), vec![(1000, 2000), (3000, 4000), (5000, 6000)]);
    assert_eq!(d.captions[1].id, "cap2");
    assert_eq!(d.captions[1].text, "typed by hand");
    assert!(d.captions[1].words.is_empty());
}

#[test]
fn it_is_trimmed_to_the_free_space_between_its_neighbours() {
    let mut d = doc(&[(1000, 2000), (3000, 4000)]);
    add(&mut d, 1500, 3500);
    assert_eq!(spans(&d), vec![(1000, 2000), (2000, 3000), (3000, 4000)]);
}

#[test]
fn it_stops_at_the_next_caption_and_never_jumps_past_it() {
    let mut d = doc(&[(1800, 2000)]);
    add(&mut d, 1000, 6000);
    assert_eq!(spans(&d), vec![(1000, 1800), (1800, 2000)]);
}

#[test]
fn a_sliver_of_free_space_is_stepped_over() {
    let mut d = doc(&[(0, 950), (1100, 1300)]);
    add(&mut d, 900, 3000);
    assert_eq!(spans(&d), vec![(0, 950), (1100, 1300), (1300, 3000)]);
}

#[test]
fn with_no_free_space_it_takes_its_place_and_its_neighbours_stop_at_its_edges() {
    let mut d = doc(&[(1000, 2000), (2199, 4000)]);
    add(&mut d, 1500, 3500);
    assert_eq!(spans(&d), vec![(1000, 1500), (1500, 3500), (3500, 4000)]);
}

#[test]
fn at_the_very_end_it_gets_the_last_moment_and_a_second_one_goes_right_before_it() {
    let mut d = doc(&[]);
    add(&mut d, 10_000, 12_000);
    assert_eq!(spans(&d), vec![(9800, 10_000)]);
    add(&mut d, 10_000, 12_000);
    assert_eq!(spans(&d), vec![(9600, 9800), (9800, 10_000)]);
}

#[test]
fn adding_a_caption_turns_show_captions_on() {
    let mut d = doc(&[]);
    d.settings.captions.enabled = false;
    add(&mut d, 1000, 3000);
    assert!(d.settings.captions.enabled);
}

#[test]
fn a_new_transcript_turns_show_captions_on_and_an_empty_one_leaves_it() {
    let mut d = doc(&[(0, 1000)]);
    d.settings.captions.enabled = false;
    let captions = d.captions.clone();
    apply(&mut d, EditOp::SetCaptions { captions: vec![] });
    assert!(!d.settings.captions.enabled);
    apply(&mut d, EditOp::SetCaptions { captions });
    assert!(d.settings.captions.enabled);
}

#[test]
fn a_caption_asked_for_with_no_length_gets_the_shortest_one() {
    let mut d = doc(&[]);
    add(&mut d, 1000, 1000);
    assert_eq!(spans(&d), vec![(1000, 1200)]);
}

#[test]
fn an_added_caption_is_drawn_whatever_the_animation() {
    let mut d = doc(&[(0, 4000)]);
    let (w, h) = (1280u32, 720u32);
    for animation in [CaptionAnim::None, CaptionAnim::Fade, CaptionAnim::Words] {
        d.settings.captions.animation = animation;
        let mut out = vec![0u8; (w * h * 4) as usize];
        let style = &d.settings.captions;
        let shown = captiondraw::shown_at(&d.captions, style, [239, 68, 68], (w, h), 2000);
        captiondraw::draw(&mut out, w, h, &shown.expect("a caption is up"));
        let white = out.chunks_exact(4).filter(|p| p[0] > 200).count();
        assert!(white > 50, "{animation:?} drew {white} text pixels");
    }
}
