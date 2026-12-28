use crate::sound::dsp::filter::{Filter, Shape};
use crate::sound::SR;

// A piece of sound: as many samples on the left as on the right.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Stereo {
    pub l: Vec<f32>,
    pub r: Vec<f32>,
}

impl Stereo {
    pub fn silent(n: usize) -> Self {
        Self {
            l: vec![0.0; n],
            r: vec![0.0; n],
        }
    }

    pub fn secs(s: f32) -> Self {
        Self::silent((s * SR).ceil() as usize)
    }

    // From the middle, or from -1 (left) to 1 (right). As loud wherever it stands.
    pub fn from_mono(x: &[f32], pan: f32) -> Self {
        let (a, b) = sides(pan);
        Self {
            l: x.iter().map(|v| v * a).collect(),
            r: x.iter().map(|v| v * b).collect(),
        }
    }

    pub fn len(&self) -> usize {
        self.l.len()
    }

    pub fn is_empty(&self) -> bool {
        self.l.is_empty()
    }

    // Lays `other` over this from sample `at` on. What does not fit is left out.
    pub fn add(&mut self, other: &Stereo, at: usize, gain: f32) {
        self.add_at(&other.l, &other.r, at, (gain, gain));
    }

    // The same with a loudness of its own for each side.
    pub fn add_sides(&mut self, other: &Stereo, at: usize, gains: (f32, f32)) {
        self.add_at(&other.l, &other.r, at, gains);
    }

    pub fn add_mono(&mut self, x: &[f32], at: usize, gain: f32, pan: f32) {
        let (a, b) = sides(pan);
        self.add_at(x, x, at, (gain * a, gain * b));
    }

    fn add_at(&mut self, l: &[f32], r: &[f32], at: usize, (a, b): (f32, f32)) {
        if at >= self.len() {
            return;
        }
        for (to, v) in self.l[at..].iter_mut().zip(l) {
            *to += v * a;
        }
        for (to, v) in self.r[at..].iter_mut().zip(r) {
            *to += v * b;
        }
    }

    pub fn gain(&mut self, by: f32) {
        self.each(|v| v * by);
    }

    pub fn each(&mut self, mut f: impl FnMut(f32) -> f32) {
        for v in self.l.iter_mut().chain(&mut self.r) {
            *v = f(*v);
        }
    }

    pub fn tint(&mut self, shapes: &[Shape]) {
        let one = |x: &mut [f32]| shapes.iter().for_each(|&s| Filter::new(s).all(x));
        rayon::join(|| one(&mut self.l), || one(&mut self.r));
    }

    pub fn peak(&self) -> f32 {
        let all = self.l.iter().chain(&self.r);
        all.fold(0.0, |a: f32, v| a.max(v.abs()))
    }

    // How wide it is below and above `hz`: 0 is the same on both sides, 1 leaves it as it is.
    pub fn widen(&mut self, hz: f32, below: f32, above: f32) {
        let mut low = Filter::low(hz);
        for (l, r) in self.l.iter_mut().zip(&mut self.r) {
            let (mid, side) = ((*l + *r) * 0.5, (*l - *r) * 0.5);
            let deep = low.run(side);
            let side = deep * below + (side - deep) * above;
            (*l, *r) = (mid + side, mid - side);
        }
    }
}

pub fn sides(pan: f32) -> (f32, f32) {
    let a = (pan.clamp(-1.0, 1.0) + 1.0) * std::f32::consts::FRAC_PI_4;
    (
        a.cos() * std::f32::consts::SQRT_2,
        a.sin() * std::f32::consts::SQRT_2,
    )
}
