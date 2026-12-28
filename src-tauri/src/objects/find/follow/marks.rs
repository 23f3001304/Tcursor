// Two points on both sides of an edge, and how bright each of them was.
type Mark = [(i32, i32, u8); 2];

// Points of a picture that are easy to find again. Places count from the corner of the area they were taken from.
#[derive(Clone, Default)]
pub struct Marks {
    all: Vec<Mark>,
}

// A grey picture.
#[derive(Clone, Copy)]
pub struct Grey<'a> {
    pub px: &'a [u8],
    pub w: i32,
    pub h: i32,
}

// left, top, width and height in points.
pub type Area = [i32; 4];
pub type Way = (i32, i32);

const ACROSS: i32 = 28;
const DOWN: i32 = 20;
// How much brighter one point has to be than the next to be found again.
const EDGE: u8 = 18;
// The most that a point may differ and still count as the same one: films are not exact.
const SAME: u8 = 22;
// Of the points that can be seen, this many have to be found.
const ENOUGH: f32 = 0.72;
const FEWEST: usize = 10;
// So many are looked at first. Places that fail there are not looked at any closer.
const FIRST: usize = 40;
// A prime number larger than there are marks.
const MIX: usize = 7919;

impl Grey<'_> {
    pub fn at(&self, x: i32, y: i32) -> Option<u8> {
        let there = x >= 0 && y >= 0 && x < self.w && y < self.h;
        there.then(|| self.px[(y * self.w + x) as usize])
    }

    // How clear the edge to the next point is, and whether that is the one to the right (1, 0) or below (0, 1).
    fn edge(&self, x: i32, y: i32) -> (u8, Way) {
        let own = self.at(x, y);
        let to = |(dx, dy): Way| {
            let next = own.zip(self.at(x + dx, y + dy));
            (next.map_or(0, |(a, b)| a.abs_diff(b)), (dx, dy))
        };
        to((1, 0)).max(to((0, 1)))
    }
}

impl Marks {
    // The clearest point of every small field of the area, as far as it is in the picture.
    pub fn of(pic: Grey, [x, y, w, h]: Area, wanted: impl Fn(i32, i32) -> bool) -> Marks {
        let (fw, fh) = ((w / ACROSS).max(4), (h / DOWN).max(4));
        let mut all = Vec::new();
        for fy in (0..h).step_by(fh as usize) {
            for fx in (0..w).step_by(fw as usize) {
                let field = (fy..(fy + fh).min(h)).step_by(2);
                let field =
                    field.flat_map(|b| (fx..(fx + fw).min(w)).step_by(2).map(move |a| (a, b)));
                let field = field.filter(|(a, b)| wanted(x + a, y + b));
                let best = field.max_by_key(|(a, b)| pic.edge(x + a, y + b).0);
                let Some((a, b)) = best else { continue };
                let (clear, (dx, dy)) = pic.edge(x + a, y + b);
                if clear >= EDGE {
                    let own = |a, b| (a, b, pic.at(x + a, y + b).unwrap_or(0));
                    all.push([own(a, b), own(a + dx, b + dy)]);
                }
            }
        }
        // Mixed up, so that the first few are from all over the area.
        let n = all.len();
        Marks {
            all: (0..n).map(|i| all[i * MIX % n]).collect(),
        }
    }

    pub fn enough(&self) -> bool {
        self.all.len() >= FEWEST
    }

    // How many of the first `most` are not found with the area's corner at `at`, as a share. None when too few of
    // them would be in the picture.
    fn missing(&self, pic: Grey, at: Way, most: usize) -> Option<f32> {
        let some = &self.all[..self.all.len().min(most)];
        let (mut seen, mut lost) = (0, 0);
        for pair in some {
            let now = pair.map(|(x, y, _)| pic.at(at.0 + x, at.1 + y));
            if let [Some(a), Some(b)] = now {
                seen += 1;
                let far = |v: u8, own: u8| v.abs_diff(own) > SAME;
                lost += (far(a, pair[0].2) || far(b, pair[1].2)) as usize;
            }
        }
        (seen * 5 >= some.len() * 2 && seen >= FEWEST / 2).then(|| lost as f32 / seen as f32)
    }

    pub fn are_at(&self, pic: Grey, at: Way) -> bool {
        self.missing(pic, at, usize::MAX)
            .is_some_and(|m| m < 1.0 - ENOUGH)
    }

    // The place of these where most of the marks are. The first of several that are as good wins.
    pub fn find(&self, pic: Grey, places: impl Iterator<Item = Way>) -> Option<Way> {
        let mut best: Option<(f32, Way)> = None;
        for at in places {
            let quick = self.missing(pic, at, FIRST);
            if quick.is_none_or(|m| m > 1.0 - ENOUGH + 0.1) {
                continue;
            }
            let Some(m) = self.missing(pic, at, usize::MAX) else {
                continue;
            };
            if m < 1.0 - ENOUGH && best.is_none_or(|(b, _)| m < b - 0.01) {
                best = Some((m, at));
            }
        }
        best.map(|(_, at)| at)
    }
}

// Places around `at`, the nearest first: up and down as far as a page can scroll, then sideways, then a little in
// every direction, as when a window is dragged.
pub fn places(at: Way, far: i32) -> impl Iterator<Item = Way> {
    const NEAR: i32 = 64;
    let line = move || (1..=far).flat_map(|d| [-d, d]);
    let rings = (1..=NEAR).flat_map(|r| {
        let sides = (-r..=r).flat_map(move |i| [(i, -r), (i, r)]);
        sides.chain((1 - r..r).flat_map(move |i| [(-r, i), (r, i)]))
    });
    let up = line().map(|d| (0, d));
    let aside = line().map(|d| (d, 0));
    std::iter::once((0, 0))
        .chain(up)
        .chain(aside)
        .chain(rings)
        .map(move |(x, y)| (at.0 + x, at.1 + y))
}
