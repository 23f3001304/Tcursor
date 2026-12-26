use super::layout;
use crate::edit::captions::Caption;
use crate::settings::captions::{CaptionSize, CaptionStyle};

#[test]
fn a_full_line_stays_inside_every_frame_shape() {
    let c = Caption {
        id: "c0".into(),
        start_ms: 1000,
        end_ms: 3000,
        text: "forty two characters fill one caption line and then a second one".into(),
        words: vec![],
    };
    for (ow, oh) in [(1080, 1920), (1080, 1080), (1440, 1080), (720, 1280)] {
        for size in [CaptionSize::S, CaptionSize::M, CaptionSize::L] {
            let s = CaptionStyle {
                size,
                ..Default::default()
            };
            let l = layout(&c, &s, ow, oh, 2000);
            assert!(
                l.pill[0] >= 0.0 && l.pill[0] + l.pill[2] <= ow as f32,
                "{ow}x{oh} {size:?}: {:?}",
                l.pill
            );
        }
    }
}
