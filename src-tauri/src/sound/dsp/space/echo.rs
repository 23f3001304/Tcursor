use crate::sound::dsp::filter::Filter;
use crate::sound::dsp::stereo::Stereo;
use crate::sound::SR;

// Repeats that go from side to side, each darker than the one before.
#[derive(Clone, Copy, Debug)]
pub struct Echo {
    pub secs: f32,
    pub again: f32,
    pub low: f32,
    pub high: f32,
}

impl Echo {
    // Only the repeats, without the sound itself.
    pub fn answer(&self, x: &Stereo) -> Stereo {
        let n = x.len();
        let back = ((self.secs * SR) as usize).max(1);
        let mut out = Stereo::silent(n);
        let mut dull = [Filter::low(self.high), Filter::low(self.high)];
        let mut thin = [Filter::high(self.low), Filter::high(self.low)];
        for i in back..n {
            let o = i - back;
            // INVARIANT: the sound goes in on the left only and crosses with every repeat.
            let a = (x.l[o] + x.r[o]) * 0.5 + out.r[o] * self.again;
            let b = out.l[o] * self.again.max(0.6);
            out.l[i] = thin[0].run(dull[0].run(a));
            out.r[i] = thin[1].run(dull[1].run(b));
        }
        out
    }
}
