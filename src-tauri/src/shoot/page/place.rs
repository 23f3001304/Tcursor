use super::keys;
use super::set::Set;
use super::thing::Thing;
use crate::shoot::run::stage::{Pulse, Stage, Touch, View};
use serde_json::{json, Value};

const FRAME_MS: f64 = 1000.0 / 60.0;
const BLINK_MS: f64 = 530.0;

fn thing(v: Value) -> Result<Option<Thing>, String> {
    serde_json::from_value(v)
        .map_err(|e| format!("The page answers in a way TCursor does not know: {e}"))
}

impl Stage for Set {
    fn size(&self) -> [f32; 2] {
        self.size
    }

    fn things(&mut self) -> Result<Vec<Thing>, String> {
        let all = self.ask("__tree.all()")?;
        serde_json::from_value(all).map_err(|e| format!("The page cannot be read: {e}"))
    }

    fn under(&mut self, [x, y]: [f32; 2]) -> Result<Option<Thing>, String> {
        thing(self.ask(&format!("__tree.under({x}, {y})"))?)
    }

    fn again(&mut self, id: u32) -> Result<Option<Thing>, String> {
        thing(self.ask(&format!("__tree.one({id})"))?)
    }

    fn reaches(&mut self, id: u32, [x, y]: [f32; 2]) -> Result<bool, String> {
        Ok(self.ask(&format!("__tree.over({id}, {x}, {y})"))? == true)
    }

    fn focus(&mut self) -> Result<Option<Thing>, String> {
        thing(self.ask("__tree.focus()")?)
    }

    fn scroller(&mut self, id: u32) -> Result<Option<[f32; 4]>, String> {
        let r = self.ask(&format!("__tree.scroller({id})"))?;
        serde_json::from_value(r).map_err(|e| e.to_string())
    }

    fn words(&mut self) -> Result<(String, String), String> {
        let said = self
            .web
            .talk
            .eval("[document.title, window.__tree?.words() ?? '']")?;
        let one = |i: usize| said[i].as_str().unwrap_or_default().to_string();
        Ok((one(0), one(1)))
    }

    fn view(&mut self, part: Option<[f32; 4]>) -> Result<View, String> {
        let [w, h] = self.size;
        let [x, y, pw, ph] = part.unwrap_or([0.0, 0.0, 1.0, 1.0]);
        // A cut-out comes as sharp as the page can be drawn.
        let scale = if part.is_some() {
            1.0
        } else {
            1.0 / self.sharp
        };
        let clip =
            json!({"x": x * w, "y": y * h, "width": pw * w, "height": ph * h, "scale": scale});
        let jpeg = self.shoot(json!({"format": "jpeg", "quality": 90, "clip": clip}))?;
        let px = |v: f32| (v * self.sharp * scale).round() as u32;
        Ok(View {
            jpeg,
            w: px(pw * w),
            h: px(ph * h),
        })
    }

    fn touch(&mut self, at: [f32; 2], how: Touch) -> Result<(), String> {
        let left = |held: u32| json!({"button": "left", "buttons": held, "clickCount": 1});
        match how {
            Touch::Down => {
                self.mouse(at, "mousePressed", left(1))?;
                self.typing = self.focus()?.is_some_and(|f| f.field.is_some());
                self.now = 0.0;
                self.dark = false;
                self.web.talk.eval("window.__tidy?.caret(true)").map(drop)
            }
            Touch::Up => self.mouse(at, "mouseReleased", left(0)),
            Touch::Move => self.mouse(at, "mouseMoved", json!({})),
        }
    }

    fn wheel(&mut self, at: [f32; 2], down: f32) -> Result<(), String> {
        self.mouse(at, "mouseWheel", json!({"deltaX": 0, "deltaY": down}))
    }

    fn letter(&mut self, c: char) -> Result<(), String> {
        self.press(keys::letter(c))
    }

    fn key(&mut self, name: &str) -> Result<(), String> {
        self.press(keys::named(name))
    }

    fn open(&mut self, address: &str) -> Result<(), String> {
        self.web.talk.door.loading = true;
        let said = self.tell("Page.navigate", json!({"url": address}))?;
        if let Some(e) = said["errorText"].as_str() {
            return Err(format!("{address} cannot be opened ({e})."));
        }
        self.typing = false;
        // Another place of the same page is there at once.
        self.web.talk.door.loading &= said["loaderId"].is_string();
        self.arrive()
    }

    fn pass(&mut self) -> Result<Pulse, String> {
        if self.web.talk.door.loading {
            self.arrive()?;
        }
        self.now += FRAME_MS;
        let dark = self.typing && self.now % (2.0 * BLINK_MS) >= BLINK_MS;
        let blinks = dark != self.dark;
        self.dark = dark;
        let script = format!(
            "__tidy.caret({}); __clock.step({FRAME_MS}).concat(__tidy.fresh ? __tidy.run() : [])",
            !dark
        );
        let mut said = self.ask(&script)?;
        let did = said
            .as_array_mut()
            .map(|a| a.split_off(2.min(a.len())))
            .unwrap_or_default();
        self.tidied
            .extend(did.iter().filter_map(|d| Some(d.as_str()?.to_string())));
        let moved = said[0] == true || std::mem::take(&mut self.touched) || blinks;
        self.film(moved)?;
        Ok(Pulse {
            moved,
            busy: said[1] == true || self.web.talk.door.loading,
        })
    }

    fn turned_away(&mut self) -> Option<String> {
        self.web.talk.door.turned_away.take()
    }
}
