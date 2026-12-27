use super::line::{area, P2};

// Exact enough that three points never seem to turn both ways.
fn turn(a: P2, b: P2, c: P2) -> f64 {
    let [a, b, c] = [a, b, c].map(|p| p.map(f64::from));
    (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0])
}

fn within(a: P2, b: P2, c: P2, p: P2, least: f64) -> bool {
    turn(a, b, p) >= least && turn(b, c, p) >= least && turn(c, a, p) >= least
}

// The corner of the outline that a hole can be joined to: seen from the hole's most right point in
// a straight line to the right, without anything in between.
fn bridge(line: &[u32], points: &[P2], from: P2) -> Option<usize> {
    let n = line.len();
    let at = |i: usize| points[line[i % n] as usize];
    let mut best: Option<(f32, usize)> = None;
    for i in 0..n {
        let (a, b) = (at(i), at(i + 1));
        if a[1] <= from[1] && b[1] >= from[1] && a[1] != b[1] {
            let x = a[0] + (from[1] - a[1]) / (b[1] - a[1]) * (b[0] - a[0]);
            if x >= from[0] - 1e-9 && best.is_none_or(|(o, _)| x < o) {
                best = Some((x, if a[0] > b[0] { i } else { (i + 1) % n }));
            }
        }
    }
    let (x, mut to) = best?;
    let (hit, corner) = ([x, from[1]], at(to));
    let (a, b, c) = match corner[1] < from[1] {
        true => (from, corner, hit),
        false => (from, hit, corner),
    };
    let mut steep = f32::MAX;
    for i in 0..n {
        let p = at(i);
        if p != corner && p[0] > from[0] && within(a, b, c, p, 0.0) {
            let lean = (p[1] - from[1]).abs() / (p[0] - from[0]);
            let open = turn(at(i + n - 1), p, at(i + 1)) <= 0.0;
            if open && lean < steep {
                (steep, to) = (lean, i);
            }
        }
    }
    Some(to)
}

// The first outline without the others in it, as faces. The outline goes against the clock, the
// holes with it.
pub fn filled(loops: &[Vec<P2>]) -> (Vec<P2>, Vec<[u32; 3]>) {
    let points: Vec<P2> = loops.iter().flatten().copied().collect();
    let mut faces = vec![];
    let Some(outer) = loops.first() else {
        return (points, faces);
    };
    let mut line: Vec<u32> = (0..outer.len() as u32).collect();
    let mut from = outer.len() as u32;
    let mut holes: Vec<Vec<u32>> = vec![];
    for h in &loops[1..] {
        // A hole that its round edge has closed is no hole.
        if area(h) < 0.0 {
            holes.push((from..from + h.len() as u32).collect());
        }
        from += h.len() as u32;
    }
    let right = |h: &Vec<u32>| {
        let x = |i: usize| points[h[i] as usize][0];
        (0..h.len())
            .max_by(|a, b| x(*a).total_cmp(&x(*b)))
            .unwrap_or(0)
    };
    holes.sort_by(|a, b| {
        let x = |h: &Vec<u32>| points[h[right(h)] as usize][0];
        x(b).total_cmp(&x(a))
    });
    for h in &holes {
        let r = right(h);
        let Some(to) = bridge(&line, &points, points[h[r] as usize]) else {
            continue;
        };
        let round = (0..=h.len()).map(|k| h[(r + k) % h.len()]);
        let more: Vec<u32> = round.chain([line[to]]).collect();
        line.splice(to + 1..to + 1, more);
    }
    cut(&points, line, &mut faces);
    (points, faces)
}

// Cuts one corner after the other off, the ones without anything in them first.
fn cut(points: &[P2], mut line: Vec<u32>, faces: &mut Vec<[u32; 3]>) {
    let at = |i: u32| points[i as usize];
    let (mut i, mut since) = (0, 0);
    while line.len() > 2 {
        let n = line.len();
        let (a, b, c) = (line[(i + n - 1) % n], line[i % n], line[(i + 1) % n]);
        let (pa, pb, pc) = (at(a), at(b), at(c));
        let wide = turn(pa, pb, pc);
        // After a whole round without a free corner a point on the edge is allowed, then any corner
        // that turns the right way, then any at all: the outline crosses itself.
        let least = if since < n { 0.0 } else { 1e-13 };
        let free = || {
            line.iter().all(|k| {
                let p = at(*k);
                p == pa || p == pb || p == pc || !within(pa, pb, pc, p, least)
            })
        };
        let good = match since / n {
            0 | 1 => wide >= 0.0 && free(),
            2 => wide >= 0.0,
            _ => true,
        };
        if good {
            if wide > 0.0 {
                faces.push([a, b, c]);
            }
            line.remove(i % n);
            // Going on two corners later gives faces that are less thin.
            i = if i % n == 0 { 1 } else { i % n };
            since = 0;
        } else {
            i = (i + 1) % n;
            since += 1;
        }
    }
}
