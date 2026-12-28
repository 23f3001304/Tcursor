use super::super::super::draw::line::{between, rounded};
use super::super::super::draw::outline;
use super::super::super::draw::way::way;
use super::super::super::live::Live;
use super::super::super::places::{path, Places};
use super::Bodies;
use crate::edit::art::part::kinds::{Kind, Tip};
use crate::edit::art::part::spot::Spot;
use crate::edit::art::part::Part;
use crate::edit::art::ready::icons::{filled, icon};
use crate::export::looks::core::space::P2;
use crate::export::looks::solid::place::{cross, dot, long, sub, unit, P3};
use crate::export::looks::solid::shapes::{ball, cone, pipe, pull};
use crate::export::looks::solid::Place;

fn closed(line: &[P2]) -> impl Iterator<Item = [P2; 2]> + '_ {
    let n = line.len();
    let all = (0..n).map(move |i| [line[i], line[(i + 1) % n]]);
    all.filter(|e| e[0] != e[1])
}

// The lines of a part in the units around it: to the right, down and towards the viewer.
pub fn lines(p: &Part, l: &Live, places: &Places, fine: f32) -> Vec<Vec<P3>> {
    if p.kind == Kind::Line {
        let (dx, dy) = (l.or(&p.x, 0.0), l.or(&p.y, 0.0));
        let on = |[x, y, z]: P3| [x + dx, y + dy, z];
        if !p.curve.is_empty() {
            let line = way(p, l).into_iter();
            return vec![line.map(|[x, y]| on([x, y, 0.0])).collect()];
        }
        let own = |q: &Spot| on(q.0.each_ref().map(|n| l.num(n)));
        let line: Vec<P3> = p.points.iter().map(own).collect();
        return vec![rounded(&line, l.or(&p.round, 0.0))];
    }
    let flat = outline(p, l, places, fine).into_iter();
    flat.map(|line| line.into_iter().map(|[x, y]| [x, y, 0.0]).collect())
        .collect()
}

// Outlines as one body, `deep` thick.
pub fn pulled(lines: &[Vec<P2>], mid: P2, k: f32, deep: f32, round: f32) -> Bodies {
    let on = |p: P2| [(p[0] - mid[0]) * k, (p[1] - mid[1]) * k];
    let lines: Vec<Vec<P2>> = lines
        .iter()
        .filter(|l| l.len() > 2)
        .map(|l| l.iter().map(|p| on(*p)).collect())
        .collect();
    let edges: Vec<[P2; 2]> = lines.iter().flat_map(|l| closed(l)).collect();
    match edges.is_empty() {
        true => Vec::new(),
        false => vec![(pull(&edges, deep, round), Place::STILL)],
    }
}

// Turns what stands upright into a way.
fn along(way: P3) -> Place {
    let y = unit(way);
    let flat = [0.0, 0.0, 1.0];
    let x = match long(cross(y, flat)) > 1e-4 {
        true => unit(cross(y, flat)),
        false => [1.0, 0.0, 0.0],
    };
    let z = cross(x, y);
    Place([0, 1, 2].map(|r| [x[r], y[r], z[r], 0.0]))
}

// A head at the end of a line that comes from `from`.
fn tip(kind: Tip, at: P3, from: P3, thick: f32) -> Option<(super::Arc<super::Mesh>, Place)> {
    match kind {
        Tip::None => None,
        Tip::Dot => Some((ball(thick * 1.1), Place::at(at))),
        Tip::Arrow => {
            let place = Place::at(at).after(&along(sub(at, from)));
            Some((cone(thick * 3.2, thick * 1.5, 0.0, thick * 0.25), place))
        }
    }
}

// Lines as round tubes of which `draw` is there, from 0 to 1.
pub fn tubes(
    lines: &[Vec<P3>],
    mid: P2,
    k: f32,
    thick: f32,
    draw: f32,
    ring: bool,
    tips: [Tip; 2],
) -> Bodies {
    let mut out = Vec::new();
    for line in lines.iter().filter(|l| l.len() > 1) {
        let up = |p: &P3| [(p[0] - mid[0]) * k, (mid[1] - p[1]) * k, p[2] * k];
        let mut line: Vec<P3> = line.iter().map(up).collect();
        let whole = draw >= 0.999;
        if !whole {
            line = between(&line, 0.0, draw.max(0.0));
        }
        if line.len() < 2 {
            continue;
        }
        let (first, last) = (line[0], line[line.len() - 1]);
        let gap = sub(first, last);
        let meets = dot(gap, gap) < 1e-10;
        out.push((
            pipe(
                &line,
                thick / 2.0,
                whole && (ring || meets) && line.len() > 2,
            ),
            Place::STILL,
        ));
        let from = |i: usize| line[i.min(line.len() - 1)];
        out.extend(tip(tips[0], first, from(1), thick));
        out.extend(tip(tips[1], last, from(line.len() - 2), thick));
    }
    out
}

// An icon: its lines as tubes, or its areas as bodies when it is a filled one.
pub fn icon_of(name: &str, [w, h]: [f32; 2], thick: f32, deep: f32, draw: f32) -> Bodies {
    let k = [w / 24.0, h / 24.0];
    let on = |q: P2| [(q[0] - 12.0) * k[0], (q[1] - 12.0) * k[1]];
    let paths = icon(name).into_iter().flatten().filter_map(path);
    let all = paths.map(|o| {
        let lines = o.flat(0.03).into_iter();
        let lines: Vec<Vec<P2>> = lines.map(|l| l.into_iter().map(on).collect()).collect();
        let flat = |l: &Vec<P2>| l.iter().map(|[x, y]| [*x, *y, 0.0]).collect();
        match filled(name) {
            true => pulled(&lines, [0.0; 2], 1.0, deep, deep * 0.14),
            false => tubes(
                &lines.iter().map(flat).collect::<Vec<_>>(),
                [0.0; 2],
                1.0,
                thick,
                draw,
                false,
                Default::default(),
            ),
        }
    });
    all.flatten().collect()
}

pub fn part(p: &Part, l: &Live, size: [f32; 2], deep: f32, draw: f32) -> Bodies {
    let name = match p.icon.as_str() {
        "row" => l.row.map_or("", |r| r.icon.as_str()),
        name => name,
    };
    let unit = size[0] / super::frame(p, l)[2].max(1e-3);
    let thick = p.thick.as_ref().map_or(size[0] / 9.0, |t| l.num(t) * unit);
    icon_of(name, size, thick, deep, draw)
}
