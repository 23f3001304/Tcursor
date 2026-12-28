use super::clicks::Click;
use super::only::Known;
use super::told::Moment;
use crate::edit::art::{self, Art, GRAPHIC};
use crate::edit::captions::Caption;
use crate::edit::look::Look;
use crate::edit::made::{is_made, Made};
use crate::export::looks::catalog::{entry, Need};
use crate::export::looks::made::time::flash::Guard;
use crate::export::scene::Scene;
use crate::export::types::{Camera, FramePoint};
use std::sync::OnceLock;

// A ten second video for tests: a pointer that crosses the window, three clicks and a spoken line.
pub struct Given<'a> {
    pub scene: &'a Scene,
    pub out: (u32, u32),
    pub screen: (u32, u32),
    pub cam: Camera,
    pub clicks: Vec<Click>,
    pub captions: Vec<Caption>,
    pub webcam: bool,
    pub known: Vec<Known>,
}

pub const ALL_MS: u32 = 10_000;

fn calm() -> &'static Guard {
    static CALM: OnceLock<Guard> = OnceLock::new();
    CALM.get_or_init(Guard::default)
}

impl Given<'_> {
    pub fn new(scene: &Scene, out: (u32, u32), screen: (u32, u32)) -> Given<'_> {
        let at = |x: f32, y: f32| FramePoint {
            x: x * screen.0 as f32,
            y: y * screen.1 as f32,
        };
        let click = |out_ms, x, y| Click {
            out_ms,
            at: at(x, y),
        };
        Given {
            scene,
            out,
            screen,
            cam: Camera {
                cx: out.0 as f32 / 2.0,
                cy: out.1 as f32 / 2.0,
                scale: 1.0,
            },
            clicks: vec![
                click(1050, 0.4, 0.45),
                click(2000, 0.6, 0.5),
                click(4000, 0.3, 0.7),
            ],
            captions: vec![Caption {
                id: "c0".into(),
                start_ms: 1200,
                end_ms: 6000,
                text: "Everything on your screen, told well".into(),
                words: Vec::new(),
            }],
            webcam: false,
            known: Vec::new(),
        }
    }

    // The view one frame ago: the camera is on its way.
    fn before(&self) -> Camera {
        Camera {
            cx: self.cam.cx - 8.0,
            ..self.cam
        }
    }

    pub fn at(&self, out_ms: u32) -> Moment<'_> {
        let r = self.scene.screen.rect;
        let part = out_ms as f32 / ALL_MS as f32;
        let cur = |part: f32| FramePoint {
            x: r.x + r.w * (0.2 + 0.6 * part),
            y: r.y + r.h * 0.5,
        };
        Moment {
            out: self.out,
            out_ms,
            all_ms: ALL_MS,
            scene: self.scene,
            cam: self.cam,
            cur: cur(part),
            follow: cur(part - 0.01),
            was: Some((self.before(), cur(part - 0.002))),
            dt: 1.0 / 60.0,
            screen: self.screen,
            clicks: &self.clicks,
            captions: &self.captions,
            lines: [0.0; 2],
            webcam: self.webcam,
            face: self.webcam.then_some((1280, 720)),
            known: &self.known,
            guard: calm(),
        }
    }

    // A look as the editor makes it, with everything it needs.
    pub fn look(key: &str, start_ms: u32, end_ms: u32) -> Look {
        let needs = entry(key).map_or(&[][..], |e| &e.needs);
        let mut look = serde_json::json!({
            "id": "look0", "look": key, "start_ms": start_ms, "end_ms": end_ms
        });
        if needs.contains(&Need::Rect) {
            look["rect"] = serde_json::json!([0.3, 0.3, 0.3, 0.25]);
        }
        if needs.contains(&Need::Parts) {
            look["parts"] = serde_json::json!([[0.1, 0.1, 0.3, 0.3], [0.5, 0.4, 0.3, 0.4]]);
        }
        if is_made(key) {
            look["made"] = serde_json::to_value(Made::simple(key)).expect("an effect");
        }
        if key == "free-text" {
            look["words"] = serde_json::json!({"text": "Hello"});
        }
        if key == GRAPHIC {
            let like = serde_json::json!({"like": "big-number"});
            let art = art::patched(&Art::default(), &like).expect("a graphic");
            look["art"] = serde_json::to_value(art).expect("a graphic");
        }
        serde_json::from_value(look).expect("a look")
    }
}
