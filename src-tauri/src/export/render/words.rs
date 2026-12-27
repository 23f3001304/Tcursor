use super::{FramePose, FrameRenderer};
use crate::export::fx::caption::captiondraw;
use crate::export::fx::click::hotkeycap;
use crate::export::fx::text::{textdraw, textlayout};
use crate::export::gpu::layer::used;

// Everything written on a frame. Two equal values draw the same pixels, so the layer is only redrawn
// (and only sent to the graphics card again) when this changes.
#[derive(PartialEq, Default)]
pub(super) struct Words {
    key: Option<(String, f32)>,
    texts: Vec<textlayout::LaidText>,
    caption: Option<captiondraw::Shown>,
}

impl Words {
    fn is_empty(&self) -> bool {
        self.key.is_none() && self.texts.is_empty() && self.caption.is_none()
    }
}

impl FrameRenderer {
    pub(super) fn write_words(&mut self, pose: &FramePose) {
        let (ow, oh) = (self.layout.out_w, self.layout.out_h);
        let accent = self.settings.ui.accent;
        let fx = &self.settings.clickfx;
        let now = Words {
            key: (fx.enabled && fx.captions)
                .then(|| {
                    let keys = &self.settings.hotkeys;
                    hotkeycap::caption_at(&self.actions, keys, pose.ev_t, hotkeycap::CAP_MS)
                })
                .flatten(),
            texts: textlayout::texts_at(&self.texts, accent, ow, oh, pose.out_t),
            // The words of the look take the place of the captions.
            caption: captiondraw::shown_at(
                if self.spoken_at(pose.out_t) {
                    &[]
                } else {
                    &self.captions
                },
                &self.settings.captions,
                accent,
                (ow, oh),
                pose.out_t,
            ),
        };
        if now == self.words {
            return;
        }
        if now.is_empty() {
            self.words_layer.clear();
        } else {
            self.words_layer.paint(|out, w, h| {
                if let Some((text, alpha)) = &now.key {
                    hotkeycap::draw_caption(out, w, h, text, *alpha);
                }
                textdraw::draw(out, w, h, &now.texts);
                if let Some(c) = &now.caption {
                    captiondraw::draw(out, w, h, c);
                }
                used(out, w, h)
            });
        }
        self.words = now;
    }
}
