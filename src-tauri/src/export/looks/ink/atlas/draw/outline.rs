use crate::export::looks::ink::letters::fonts::drawn::{edges_of, DRAWN};
use crate::export::looks::ink::letters::fonts::made::Part;
use crate::export::looks::ink::letters::fonts::{file, upm, Glyph};
use ab_glyph::{Font, FontRef, GlyphId, OutlineCurve, Point};

pub type P = [f32; 2];
pub type Edge = [P; 2];

// How far a straight piece may lie from the curve it stands for, in texels.
const FLAT: f32 = 0.02;

fn curve(out: &mut Vec<Edge>, a: P, bulge: f32, at: impl Fn(f32) -> P) {
    let n = (bulge / FLAT).sqrt().ceil().clamp(1.0, 64.0) as usize;
    let mut was = a;
    for i in 1..=n {
        let p = at(i as f32 / n as f32);
        if p != was {
            out.push([was, p]);
        }
        was = p;
    }
}

fn bend(a: P, b: P, c: P) -> f32 {
    (a[0] - 2.0 * b[0] + c[0]).hypot(a[1] - 2.0 * b[1] + c[1])
}

// The outline of a letter as straight pieces, in texels from its baseline, y down.
pub fn edges(font: &FontRef, id: GlyphId, k: f32) -> Vec<Edge> {
    let p = |p: Point| [p.x * k, -p.y * k];
    let mut out = Vec::new();
    for c in font.outline(id).map(|o| o.curves).unwrap_or_default() {
        match c {
            OutlineCurve::Line(a, b) => curve(&mut out, p(a), 0.0, |_| p(b)),
            OutlineCurve::Quad(a, b, c) => {
                let (a, b, c) = (p(a), p(b), p(c));
                curve(&mut out, a, bend(a, b, c) / 4.0, |t| {
                    let u = 1.0 - t;
                    [0, 1].map(|i| u * u * a[i] + 2.0 * u * t * b[i] + t * t * c[i])
                });
            }
            OutlineCurve::Cubic(a, b, c, d) => {
                let (a, b, c, d) = (p(a), p(b), p(c), p(d));
                let bulge = bend(a, b, c).max(bend(b, c, d)) * 0.75;
                curve(&mut out, a, bulge, |t| {
                    let u = 1.0 - t;
                    let (f, g, h, j) = (u * u * u, 3.0 * u * u * t, 3.0 * u * t * t, t * t * t);
                    [0, 1].map(|i| f * a[i] + g * b[i] + h * c[i] + j * d[i])
                });
            }
        }
    }
    out
}

// INVARIANT: every outline goes around its ink in the same way, so ink on ink stays ink. The layers of some
// emoji are drawn the other way round.
fn one_way(mut edges: Vec<Edge>) -> Vec<Edge> {
    let turn: f32 = edges.iter().map(|[a, b]| cross(*a, *b)).sum();
    if turn < 0.0 {
        edges.iter_mut().for_each(|e| e.reverse());
    }
    edges
}

// One outline of a part, with `em` texels in an em of the letter it belongs to.
pub fn one(p: &Part, id: u16, em: f32) -> Vec<Edge> {
    let Some(font) = file(p.file as usize) else {
        return Vec::new();
    };
    let (k, x, y) = (em * p.k / upm(font), p.x * em, p.y * em);
    let all = one_way(edges(font, GlyphId(id), k)).into_iter();
    all.map(|e| e.map(|p| [p[0] + x, p[1] + y])).collect()
}

pub fn drawn(parts: &[Part], em: f32) -> Vec<Edge> {
    let all = parts
        .iter()
        .flat_map(|p| p.outlines().into_iter().map(move |id| (p, id)));
    all.flat_map(|(p, id)| one(p, id, em)).collect()
}

pub fn outline(g: &Glyph, em: f32) -> Vec<Edge> {
    if g.file == DRAWN {
        let own = edges_of(g.id).unwrap_or_default();
        return own.iter().map(|e| e.map(|p| p.map(|v| v * em))).collect();
    }
    if g.made() {
        return drawn(&g.parts(), em);
    }
    let own = |f: &FontRef| edges(f, GlyphId(g.id as u16), em / upm(f));
    g.font().map_or(Vec::new(), |f| own(&f))
}

// How often the outline goes around this point.
pub fn around(edges: &[Edge], [x, y]: P) -> i32 {
    let turn = |[a, b]: &Edge| {
        let up = a[1] <= y && b[1] > y;
        if !up && !(b[1] <= y && a[1] > y) {
            return 0;
        }
        let at = a[0] + (y - a[1]) / (b[1] - a[1]) * (b[0] - a[0]);
        if at <= x {
            0
        } else if up {
            1
        } else {
            -1
        }
    };
    edges.iter().map(turn).sum()
}

fn cross(a: P, b: P) -> f32 {
    a[0] * b[1] - a[1] * b[0]
}

fn minus(a: P, b: P) -> P {
    [a[0] - b[0], a[1] - b[1]]
}

// Where along each piece the others cross it.
fn cuts(edges: &[Edge]) -> Vec<(usize, f32)> {
    let mut out = Vec::new();
    let mut order: Vec<usize> = (0..edges.len()).collect();
    let left = |e: &Edge| e[0][0].min(e[1][0]);
    let right = |e: &Edge| e[0][0].max(e[1][0]);
    order.sort_by(|&i, &j| left(&edges[i]).total_cmp(&left(&edges[j])));
    for (n, &i) in order.iter().enumerate() {
        let [a, b] = edges[i];
        let (d, end) = (minus(b, a), right(&edges[i]));
        for &j in order[n + 1..]
            .iter()
            .take_while(|&&j| left(&edges[j]) <= end)
        {
            let [c, e] = edges[j];
            if a[1].max(b[1]) < c[1].min(e[1]) || c[1].max(e[1]) < a[1].min(b[1]) {
                continue;
            }
            let f = minus(e, c);
            let k = cross(d, f);
            if k.abs() < 1e-9 {
                continue;
            }
            let (t, s) = (cross(minus(c, a), f) / k, cross(minus(c, a), d) / k);
            if (0.0..=1.0).contains(&t) && (0.0..=1.0).contains(&s) {
                out.push((i, t));
                out.push((j, s));
            }
        }
    }
    out.retain(|&(_, t)| t > 1e-4 && t < 1.0 - 1e-4);
    out.sort_by(|a, b| a.0.cmp(&b.0).then(a.1.total_cmp(&b.1)));
    out
}

// Whether two outlines meet. Letters that hang together often only share an edge, so one of them is
// moved a little to both sides.
pub fn touch(a: &[Edge], b: &[Edge]) -> bool {
    let near = |by: f32| {
        let moved = a.iter().map(|e| e.map(|p| [p[0] + by, p[1]]));
        let all: Vec<Edge> = moved.chain(b.iter().copied()).collect();
        meet(&all, a.len())
    };
    near(1.5) || near(-1.5)
}

fn meet(all: &[Edge], own: usize) -> bool {
    let (one, two) = all.split_at(own);
    let [x0, x1] = one.iter().fold([f32::MAX, f32::MIN], |s, [a, b]| {
        [s[0].min(a[0]).min(b[0]), s[1].max(a[0]).max(b[0])]
    });
    let two: Vec<&Edge> = two
        .iter()
        .filter(|[a, b]| a[0].max(b[0]) >= x0 && a[0].min(b[0]) <= x1)
        .collect();
    let crosses = |[a, b]: &Edge, [c, e]: &Edge| {
        let (d, f) = (minus(*b, *a), minus(*e, *c));
        let k = cross(d, f);
        let (t, s) = (cross(minus(*c, *a), f) / k, cross(minus(*c, *a), d) / k);
        k.abs() > 1e-9 && (0.0..=1.0).contains(&t) && (0.0..=1.0).contains(&s)
    };
    one.iter().any(|e| two.iter().any(|o| crosses(e, o)))
}

// INVARIANT: only the edge between ink and paper counts for the distance. Strokes of one letter may
// overlap (they do in most modern fonts); an edge inside the ink would show as a crack.
pub fn shell(edges: &[Edge]) -> Vec<Edge> {
    let mut cuts = cuts(edges).into_iter().peekable();
    let mut out = Vec::with_capacity(edges.len());
    for (i, &[a, b]) in edges.iter().enumerate() {
        let at = |t: f32| [0, 1].map(|k| a[k] + (b[k] - a[k]) * t);
        let mut from = 0.0;
        let mut part = |to: f32| {
            let e = [at(from), at(to)];
            from = to;
            let d = minus(e[1], e[0]);
            let long = d[0].hypot(d[1]);
            if long < 1e-6 {
                return;
            }
            let (nx, ny) = (-d[1] / long * 0.01, d[0] / long * 0.01);
            let (mx, my) = ((e[0][0] + e[1][0]) / 2.0, (e[0][1] + e[1][1]) / 2.0);
            let one = around(edges, [mx + nx, my + ny]) != 0;
            let two = around(edges, [mx - nx, my - ny]) != 0;
            if one != two {
                out.push(e);
            }
        };
        while let Some((_, t)) = cuts.next_if(|c| c.0 == i) {
            part(t);
        }
        part(1.0);
    }
    out
}
