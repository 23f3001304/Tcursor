// What a mask of the model looks like: where it lies, how clear its edge is, and whether it is a box.
pub const MASK: usize = 256;
const ALL: usize = MASK * MASK;

#[derive(Clone, Debug, PartialEq)]
pub struct Shape {
    pub on: Vec<bool>,
    pub area: usize,
    // left, top, right and bottom. The last two are the first ones outside.
    pub sides: [usize; 4],
    // How little its size depends on where exactly the edge is drawn, up to 1.
    pub firm: f32,
}

// The field of a place from 0 to 1.
fn field([x, y]: [f32; 2]) -> usize {
    let on = |v: f32| ((v * MASK as f32) as usize).min(MASK - 1);
    on(y) * MASK + on(x)
}

// Which piece every field belongs to, and how large each piece is. 0 is no piece.
fn pieces(on: &[bool]) -> (Vec<u32>, Vec<usize>) {
    let mut of = vec![0u32; ALL];
    let mut sizes = vec![0];
    let mut open = Vec::new();
    for from in 0..ALL {
        if !on[from] || of[from] > 0 {
            continue;
        }
        let nth = sizes.len() as u32;
        sizes.push(0);
        of[from] = nth;
        open.push(from);
        while let Some(i) = open.pop() {
            sizes[nth as usize] += 1;
            let (x, y) = (i % MASK, i / MASK);
            for b in y.saturating_sub(1)..=(y + 1).min(MASK - 1) {
                for a in x.saturating_sub(1)..=(x + 1).min(MASK - 1) {
                    let next = b * MASK + a;
                    if on[next] && of[next] == 0 {
                        of[next] = nth;
                        open.push(next);
                    }
                }
            }
        }
    }
    (of, sizes)
}

impl Shape {
    // Specks are left out: only pieces that somebody clicked on count, and those that are not much smaller than the
    // largest. None when nothing is there.
    pub fn of(mask: &[f32], clicks: &[[f32; 2]]) -> Option<Shape> {
        const SPECK: usize = 20;
        let all: Vec<bool> = mask.iter().map(|v| *v > 0.0).collect();
        let (of, sizes) = pieces(&all);
        let largest = *sizes.iter().max()?;
        let clicked: Vec<u32> = clicks.iter().map(|c| of[field(*c)]).collect();
        let kept = |p: u32| p > 0 && (sizes[p as usize] * SPECK >= largest || clicked.contains(&p));
        let on: Vec<bool> = of.iter().map(|p| kept(*p)).collect();
        let mut s = [MASK, MASK, 0, 0];
        for i in (0..ALL).filter(|i| on[*i]) {
            let (x, y) = (i % MASK, i / MASK);
            s = [s[0].min(x), s[1].min(y), s[2].max(x + 1), s[3].max(y + 1)];
        }
        let over = |least: f32| mask.iter().filter(|v| **v > least).count();
        let area = on.iter().filter(|v| **v).count();
        (area > 0).then(|| Shape {
            on,
            area,
            sides: s,
            firm: over(1.0) as f32 / over(-1.0) as f32,
        })
    }

    pub fn has(&self, click: [f32; 2]) -> bool {
        self.on[field(click)]
    }

    // How many of its fields the other one does not have.
    pub fn without(&self, o: &Shape) -> usize {
        self.on
            .iter()
            .zip(&o.on)
            .filter(|(a, b)| **a && !**b)
            .count()
    }

    // How far two are the same, from 0 to 1.
    pub fn same(&self, o: &Shape) -> f32 {
        let both = self.area - self.without(o);
        both as f32 / (self.area + o.area - both) as f32
    }

    // How far it is a box, with round corners or not, from 0 to 1. `wide` is how much wider than high a field is.
    pub fn boxed(&self, wide: f32) -> f32 {
        let [l, t, r, b] = self.sides;
        let (w, h) = ((r - l) as f32 * wide, (b - t) as f32);
        let missing = (w * h - self.area as f32 * wide).max(0.0);
        // What is missing are four corners outside of a quarter circle.
        let round = (missing / (4.0 - std::f32::consts::PI)).sqrt();
        let round = round.min(w.min(h) / 2.0);
        let inside = |x: usize, y: usize| {
            let (x, y) = (((x - l) as f32 + 0.5) * wide, (y - t) as f32 + 0.5);
            let far = [(x - w / 2.0).abs() - w / 2.0, (y - h / 2.0).abs() - h / 2.0];
            let [x, y] = far.map(|v| v + round);
            x.max(0.0).hypot(y.max(0.0)) + x.max(y).min(0.0) <= round
        };
        let (mut both, mut any) = (0, 0);
        for (x, y) in (t..b).flat_map(|y| (l..r).map(move |x| (x, y))) {
            let (own, should) = (self.on[y * MASK + x], inside(x, y));
            both += (own && should) as usize;
            any += (own || should) as usize;
        }
        both as f32 / any.max(1) as f32
    }
}

#[cfg(test)]
#[path = "shape_tests.rs"]
mod tests;
