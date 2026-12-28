use super::*;

const W: usize = 480;
const H: usize = 270;

// Where the thing is, how large it is and how far it is turned.
#[derive(Clone, Copy)]
struct Place {
    x: f32,
    y: f32,
    k: f32,
    turn: f32,
}

impl Place {
    // From a point of the picture to one of the thing, which is 120 wide and 80 high around 0, 0.
    fn own(&self, x: f32, y: f32) -> (f32, f32) {
        let (x, y) = ((x - self.x) / self.k, (y - self.y) / self.k);
        let (s, c) = self.turn.sin_cos();
        (x * c + y * s, y * c - x * s)
    }

    fn has(&self, x: f32, y: f32) -> bool {
        let (x, y) = self.own(x, y);
        (x / 60.0).powi(2) + (y / 40.0).powi(2) < 1.0
    }

    // A spotted thing before stripes. `scene` changes everything behind it.
    fn drawn(&self, scene: f32) -> Vec<u8> {
        let one = |i: usize| {
            let (x, y) = ((i % W) as f32 + 0.5, (i / W) as f32 + 0.5);
            let (a, b) = self.own(x, y);
            // No two places of it are alike.
            let spots = |a: f32, b: f32| {
                ((a * a * 0.004 + b * 0.21).sin() + (b * b * 0.006).cos()) * 50.0 + 120.0
            };
            match self.has(x, y) {
                true => [spots(a, b), 60.0, spots(b, a)].map(|v| v as u8),
                false => [90.0 + (x * 0.2 * scene).sin() * 50.0 + scene * 9.0; 3].map(|v| v as u8),
            }
        };
        (0..W * H).flat_map(one).collect()
    }

    fn mask(&self) -> Mask {
        let at = |i: usize| {
            let (x, y) = ((i % 128) as f32 + 0.5, (i / 128) as f32 + 0.5);
            self.has(x * W as f32 / 128.0, y * H as f32 / 128.0) as u8 * 255
        };
        Mask {
            w: 128,
            h: 128,
            px: (0..128 * 128).map(at).collect(),
        }
    }
}

fn same(a: &Mask, b: &Mask) -> f32 {
    let on = |f: &dyn Fn(bool, bool) -> bool| {
        let all = a.px.iter().zip(&b.px);
        all.filter(|(a, b)| f(**a > 127, **b > 127)).count() as f32
    };
    on(&|a, b| a && b) / on(&|a, b| a || b)
}

fn pic(rgb: &[u8]) -> Picture<'_> {
    Picture { rgb, size: (W, H) }
}

fn carried(a: (Place, f32), b: (Place, f32), to: (Place, f32), part: f32) -> (f32, f32) {
    let draw = |(p, scene): (Place, f32)| (p.drawn(scene), p.mask());
    let ((pa, ma), (pb, mb), (pt, mt)) = (draw(a), draw(b), draw(to));
    let known = |p, mask| Known { pic: pic(p), mask };
    let (got, apart) = between(known(&pa, &ma), known(&pb, &mb), pic(&pt), part).unwrap();
    (same(&got, &mt), apart)
}

const HERE: Place = Place {
    x: 160.0,
    y: 120.0,
    k: 1.0,
    turn: 0.0,
};

#[test]
fn a_shape_goes_along_with_its_thing() {
    // It speeds up, so in the middle of the time it is not in the middle of the way.
    let to = Place {
        x: 175.0,
        y: 116.0,
        k: 1.04,
        turn: 0.05,
    };
    let end = Place {
        x: 214.0,
        y: 104.0,
        k: 1.12,
        turn: 0.14,
    };
    let (same, apart) = carried((HERE, 1.0), (end, 1.0), (to, 1.0), 0.5);
    assert!(same > 0.95 && apart < 1.5, "{same}, {apart} apart");
}

#[test]
fn a_cut_is_seen() {
    let there = Place { x: 330.0, ..HERE };
    let (_, apart) = carried((HERE, 1.0), (there, 3.0), (HERE, 1.0), 0.5);
    assert!(apart > 4.0, "{apart}");
}

#[test]
fn nothing_is_carried_from_nothing() {
    let none = Mask {
        w: 8,
        h: 8,
        px: vec![0; 64],
    };
    let (p, mask) = (HERE.drawn(1.0), HERE.mask());
    let (a, b) = (
        Known {
            pic: pic(&p),
            mask: &none,
        },
        Known {
            pic: pic(&p),
            mask: &mask,
        },
    );
    assert!(between(a, b, pic(&p), 0.5).is_none());
}

#[test]
fn a_move_can_be_taken_back() {
    let m = Move([1.1, 0.2, 5.0, -0.2, 0.9, -7.0]);
    let (x, y) = m.back().unwrap().of(m.of((31.0, 17.0)));
    assert!((x - 31.0).abs() + (y - 17.0).abs() < 1e-3, "{x} {y}");
    assert_eq!(Move([1.0, 1.0, 0.0, 1.0, 1.0, 0.0]).back(), None);
}
