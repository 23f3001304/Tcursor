use super::Spot;

// How a thing has moved, was turned and has grown: a place `x, y` goes to `a x + b y + c, d x + e y + f`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Move(pub [f32; 6]);

impl Move {
    pub fn shift(x: f32, y: f32) -> Move {
        Move([1.0, 0.0, x, 0.0, 1.0, y])
    }

    pub fn of(&self, (x, y): Spot) -> Spot {
        let [a, b, c, d, e, f] = self.0;
        (a * x + b * y + c, d * x + e * y + f)
    }

    pub fn on(&self, (x, y): (i32, i32)) -> Move {
        let mut m = *self;
        m.0[2] += x as f32;
        m.0[5] += y as f32;
        m
    }

    pub fn back(&self) -> Option<Move> {
        let [a, b, c, d, e, f] = self.0;
        let all = a * e - b * d;
        let [a, b, d, e] = [e / all, -b / all, -d / all, a / all];
        (all.abs() > 0.05).then_some(Move([a, b, -a * c - b * f, d, e, -d * c - e * f]))
    }

    // The one that fits best to where the middles of the tiles have gone.
    pub fn fitted(all: &[(Spot, Spot)]) -> Option<Move> {
        let n = all.len() as f32;
        let sum = |f: &dyn Fn(&(Spot, Spot)) -> f32| all.iter().map(f).sum::<f32>();
        let (mx, my) = (sum(&|p| p.0 .0) / n, sum(&|p| p.0 .1) / n);
        let (tx, ty) = (sum(&|p| p.1 .0) / n, sum(&|p| p.1 .1) / n);
        let xx = sum(&|p| (p.0 .0 - mx).powi(2));
        let yy = sum(&|p| (p.0 .1 - my).powi(2));
        let xy = sum(&|p| (p.0 .0 - mx) * (p.0 .1 - my));
        let all_ways = xx * yy - xy * xy;
        // All in one line, or all in one place: nothing is known about the other way.
        if all.len() < 4 || all_ways < 0.02 * xx.max(yy).powi(2) {
            return None;
        }
        let line = |to: &dyn Fn(&(Spot, Spot)) -> f32| {
            let x = sum(&|p| (p.0 .0 - mx) * to(p));
            let y = sum(&|p| (p.0 .1 - my) * to(p));
            [(x * yy - y * xy) / all_ways, (y * xx - x * xy) / all_ways]
        };
        let ([a, b], [d, e]) = (line(&|p| p.1 .0 - tx), line(&|p| p.1 .1 - ty));
        Some(Move([
            a,
            b,
            tx - a * mx - b * my,
            d,
            e,
            ty - d * mx - e * my,
        ]))
    }
}
