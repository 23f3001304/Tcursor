use super::super::super::draw::line::point;
use super::super::super::live::Live;
use super::super::super::places::{frame, Places};
use super::super::body::lines::lines;
use crate::edit::art::part::spot::Spot;
use crate::edit::art::part::stage::Stream;
use crate::edit::art::part::Part;
use crate::export::looks::core::space::smooth;
use crate::export::looks::ink::kit::rnd;
use crate::export::looks::solid::place::{cross, dot, sub, unit, P3};
use crate::export::looks::solid::Place;

// What rides along without end takes this many seconds for its way when nothing is said.
const SECS: f32 = 8.0;
// It grows and shrinks in this much of its way at both ends.
const ENDS: f32 = 0.05;

// Where a part is on its way through space, with y up, and how often it has begun again.
pub struct Ride {
    pub place: Place,
    pub lap: u64,
}

// Its front looks where it goes, and its upper side stays up as far as it can.
fn ahead(way: P3) -> Place {
    let x = unit(way);
    let up = match x[1].abs() < 0.98 {
        true => [0.0, 1.0, 0.0],
        false => [0.0, 0.0, 1.0],
    };
    let z = unit(cross(x, up));
    let y = cross(z, x);
    Place([0, 1, 2].map(|r| [x[r], y[r], z[r], 0.0]))
}

fn streams(s: &Stream, p: &Part, l: &Live, line: &[P3]) -> Ride {
    let chance = |k: f32| rnd(l.i + 1, k + l.j as f32 * 2.3);
    let late = l.or(&s.loose, 0.0) * chance(11.3);
    let each = (l.i as f32 + late) / l.n.max(1) as f32;
    let way = l.or(&p.way, 0.0) + each + l.t / l.or(&s.secs, SECS).max(0.1);
    let (lap, way) = (way.floor(), way - way.floor());
    let near = [way - 0.004, way + 0.004].map(|v| point(line, v));
    let wide = l.or(&s.wide, 0.0);
    let beside = [0.0, (chance(5.1) - 0.5) * wide, (chance(7.9) - 0.5) * wide];
    let gap = sub(line[0], line[line.len() - 1]);
    let size = match dot(gap, gap) < 1.0 {
        true => 1.0,
        false => smooth(way.min(1.0 - way), 0.0, ENDS).max(1e-3),
    };
    let place = Place::at(point(line, way))
        .after(&ahead(sub(near[1], near[0])))
        .after(&Place::at(beside))
        .after(&Place::sized([size; 3]));
    Ride {
        place,
        lap: lap.abs() as u64,
    }
}

// Where a part is that rides on a line in space, or one after the other on any line. None for all others.
pub fn ride(p: &Part, l: &Live, places: &Places) -> Option<Ride> {
    let (on, _, from) = places.get(&p.along)?;
    let s = p.solid.stream.as_ref();
    if s.is_none() && on.points.iter().all(Spot::flat) {
        return None;
    }
    let [x, y, w, h] = frame(on, l);
    let [mx, my] = on.about.unwrap_or([x + w / 2.0, y + h / 2.0]);
    let own = places.get(&p.id).map_or([0.0; 2], |f| f.2);
    let at = [from[0] - own[0] + mx, own[1] - from[1] - my];
    let turn = |n| l.or(n, 0.0);
    // As the line itself stands.
    let place = Place::at([at[0], at[1], turn(&on.solid.z)])
        .after(&Place::turned([0.0, 0.0, -turn(&on.turn)]))
        .after(&Place::turned([-turn(&on.tip), 0.0, 0.0]))
        .after(&Place::turned([0.0, turn(&on.flip), 0.0]))
        .after(&Place::sized([l.or(&on.scale, 1.0); 3]))
        .after(&Place::at([-mx, my, 0.0]));
    let line = lines(on, l, places, 0.5).into_iter().next()?;
    let line: Vec<P3> = line
        .iter()
        .map(|[x, y, z]| place.put([*x, -y, *z]))
        .collect();
    match s {
        _ if line.len() < 2 => None,
        Some(s) => Some(streams(s, p, l, &line)),
        None => Some(Ride {
            place: Place::at(point(&line, l.or(&p.way, 0.0))),
            lap: 0,
        }),
    }
}
