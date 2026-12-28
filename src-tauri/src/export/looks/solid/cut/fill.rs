pub type P2 = [f32; 2];
// A piece of an outline, with what it goes around to its left.
pub type Side = [P2; 2];

// Pieces reach over each other by this part of their height, so that nothing is seen between them.
const OVER: f32 = 3e-5;

struct Piece {
    left: usize,
    right: usize,
    from: f32,
}

fn x(s: &Side, y: f32) -> f32 {
    let [a, b] = s;
    a[0] + (b[0] - a[0]) * ((y - a[1]) / (b[1] - a[1]))
}

fn ends(s: &Side) -> [f32; 2] {
    let [a, b] = [s[0][1], s[1][1]];
    [a.min(b), a.max(b)]
}

// What lies inside of outlines, however many there are and whatever lies in them, as pieces with four corners
// that go against the clock.
pub fn fill(all: &[Side]) -> Vec<[P2; 4]> {
    let mut sides: Vec<Side> = all.iter().filter(|s| s[0][1] != s[1][1]).copied().collect();
    sides.sort_by(|a, b| ends(a)[0].total_cmp(&ends(b)[0]));
    let mut steps: Vec<f32> = sides.iter().flat_map(ends).collect();
    steps.sort_by(f32::total_cmp);
    steps.dedup();
    let (Some(low), Some(high)) = (steps.first(), steps.last()) else {
        return vec![];
    };
    let over = (high - low) * OVER;
    let mut out = vec![];
    let mut done = |p: &Piece, to: f32| {
        let (l, r) = (&sides[p.left], &sides[p.right]);
        let (a, b) = (p.from - over, to + over);
        out.push([
            [x(l, p.from), a],
            [x(r, p.from), a],
            [x(r, to), b],
            [x(l, to), b],
        ]);
    };
    let (mut next, mut near, mut pieces) = (0, Vec::<usize>::new(), Vec::<Piece>::new());
    for step in steps.windows(2) {
        let (from, to) = (step[0], step[1]);
        near.retain(|i| ends(&sides[*i])[1] > from);
        while next < sides.len() && ends(&sides[next])[0] <= from {
            near.push(next);
            next += 1;
        }
        let mid = from + (to - from) / 2.0;
        near.sort_by(|a, b| x(&sides[*a], mid).total_cmp(&x(&sides[*b], mid)));
        let (mut deep, mut left, mut now) = (0, 0, vec![]);
        for i in &near {
            let was = deep;
            deep += if sides[*i][0][1] > sides[*i][1][1] {
                1
            } else {
                -1
            };
            match (was, deep) {
                (0, _) => left = *i,
                (_, 0) => now.push([left, *i]),
                _ => {}
            }
        }
        pieces.retain(|p| {
            let on = now.contains(&[p.left, p.right]);
            if !on {
                done(p, from);
            }
            on
        });
        now.retain(|n| !pieces.iter().any(|p| [p.left, p.right] == *n));
        pieces.extend(
            now.into_iter()
                .map(|[left, right]| Piece { left, right, from }),
        );
    }
    pieces.iter().for_each(|p| done(p, *high));
    out
}
