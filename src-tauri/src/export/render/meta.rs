use crate::export::color::Matrix;
use crate::export::cursor::draw::trail::Trail;
use crate::export::pipeline::probe::VideoInfo;
use crate::export::pipeline::timeline::Timeline;
use crate::export::scene::Scene;
use crate::export::types::{Camera, FramePoint};

pub struct RenderMeta {
    pub tl: Timeline,
    pub video_start: u64,
    pub video_end: u64,
    pub out_w: u32,
    pub out_h: u32,
    pub sw: u32,
    pub sh: u32,
    pub screen_bytes: usize,
    pub audio_offset_ms: i32,
    pub screen_crop: Option<(u32, u32)>,
    pub webcam_w: u32,
    pub webcam_h: u32,
    pub trim: crate::edit::model::Trim,
    pub mic_volume: f32,
    pub sys_volume: f32,
}

pub fn even_screen(w: u32, h: u32) -> (u32, u32, Option<(u32, u32)>) {
    let (ew, eh) = ((w & !1).max(2), (h & !1).max(2));
    (ew, eh, ((ew, eh) != (w, h)).then_some((ew, eh)))
}

#[derive(Clone)]
pub struct FramePose {
    pub ev_t: u32,
    pub out_t: u32,
    // The moment of the recording that is shown.
    pub film_t: u32,
    pub scene: Scene,
    pub cur: FramePoint,
    pub cam: Camera,
    pub mix: Option<crate::export::render::spans::SpanMix>,
    pub hold: Option<usize>,
    pub clip_mix: Option<crate::export::render::clipmix::ClipMix>,
    pub tilt_deg: f32,
    pub trail: Trail,
    pub follow: FramePoint,
    pub was: Option<(Camera, FramePoint)>,
    pub dt_ms: f32,
    pub cut: Option<crate::export::render::looks::Leaves>,
    // In a scene, which has no recording. The window that still leaves shows the picture of `leaves`.
    pub empty: bool,
    pub leaves: Option<u32>,
}

const WEBCAM_ROWS: u32 = 1440;

pub fn webcam_size(v: &VideoInfo) -> (u32, u32, Matrix) {
    let k = (WEBCAM_ROWS as f32 / v.h.max(1) as f32).min(1.0);
    let even = |n: u32| (((n as f32 * k).round() as u32) & !1).max(2);
    (even(v.w), even(v.h), v.matrix)
}

#[cfg(test)]
mod webcam_tests {
    use super::*;

    fn sized(w: u32, h: u32) -> (u32, u32) {
        let v = VideoInfo {
            w,
            h,
            matrix: Matrix::Bt709,
        };
        let (w, h, _) = webcam_size(&v);
        (w, h)
    }

    #[test]
    fn a_webcam_keeps_its_own_size_so_the_card_does_the_scaling() {
        assert_eq!(sized(1280, 720), (1280, 720));
        assert_eq!(sized(641, 481), (640, 480), "nv12 needs even sides");
    }

    #[test]
    fn only_a_very_tall_webcam_is_shrunk_and_it_keeps_its_shape() {
        assert_eq!(sized(3840, 2160), (2560, 1440));
        assert_eq!(
            sized(0, 0),
            (2, 2),
            "a broken header cannot ask for nothing"
        );
    }
}

#[cfg(test)]
mod even_tests {
    use super::even_screen;

    #[test]
    fn an_even_capture_is_untouched_and_needs_no_crop() {
        assert_eq!(even_screen(1920, 1080), (1920, 1080, None));
    }

    #[test]
    fn an_odd_capture_loses_one_column_or_row_and_says_so() {
        assert_eq!(even_screen(1697, 955), (1696, 954, Some((1696, 954))));
        assert_eq!(even_screen(1698, 955), (1698, 954, Some((1698, 954))));
        assert_eq!(even_screen(1, 1), (2, 2, Some((2, 2))));
    }
}
