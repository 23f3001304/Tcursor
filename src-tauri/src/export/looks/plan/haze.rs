use super::told::Told;
use crate::export::looks::core::space::smooth;

const HAZE: f32 = 0.7;
const HAZY: [&str; 3] = ["business", "text", "letters"];
// What a free text can do to the picture at the most.
pub const DARKEST: f32 = 0.85;
pub const SOFTEST: f32 = 0.03;

impl Told<'_> {
    // Ready-made words are moved, and the picture behind them does what the user wants instead of what the look
    // does by itself.
    pub(super) fn stands(&mut self) {
        let s = self.live.look.stand;
        if self.hazes() {
            let [soft, dark] = self.haze();
            self.state.b = s.dark.map_or(self.state.b, |_| dark);
            self.state.blur = s.soft.map_or(self.state.blur, |_| soft);
        }
        if let Some(pose) = self.state.stand.as_mut() {
            let [l, t, r, b] = self.room;
            pose.x += s.at[0] * (r - l);
            pose.y += s.at[1] * (b - t);
            pose.rz += s.turn;
            pose.grow *= s.size;
        }
    }

    // Whether it blurs and darkens the picture behind its words by itself.
    pub fn hazes(&self) -> bool {
        HAZY.contains(&self.live.gear.fx) || HAZY.contains(&self.live.gear.mesh)
    }

    // How much of that the user wants: blur in picture heights, and dark.
    pub fn haze(&self) -> [f32; 2] {
        let s = self.live.look.stand;
        let e = smooth(self.live.edge(HAZE), 0.0, 1.0);
        [
            SOFTEST * s.soft.unwrap_or(0.0) * e,
            DARKEST * s.dark.unwrap_or(0.0) * e,
        ]
    }

    // How much of its words can be seen, and how bright they are.
    pub fn seen(&self) -> [f32; 2] {
        let s = &self.live.look.stand;
        let ink = self.live.look.words.as_ref().map(|w| &w.ink);
        ink.map_or([s.alpha, s.light], |i| [i.alpha, i.light])
    }
}
