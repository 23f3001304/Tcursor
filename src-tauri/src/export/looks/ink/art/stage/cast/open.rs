use super::super::super::live::Live;
use crate::edit::art::part::stage::Cut;
use crate::export::looks::solid::cut::{cut, Plane};
use crate::export::looks::solid::place::{add, by, dot, lean, long, unit, P3};
use crate::export::looks::solid::{Place, Skin, Thing};

// Of two open faces that lie in each other, the smaller one stands this much out of the larger one.
const STEP: f32 = 2e-4;

// What is taken away of everything that comes now, and the colour of what that opens.
#[derive(Clone, Default)]
pub struct Blade {
    planes: Vec<Plane>,
    tone: Option<([f32; 3], f32)>,
}

impl Blade {
    // The cut of a part that stands in `on`, inside of what was cut already.
    pub fn of(c: &Cut, l: &Live, on: &Place, around: Option<Blade>) -> Option<Blade> {
        let tone = l.tone(&c.fill).filter(|_| !c.fill.is_empty());
        let turned = Place::turned([-l.or(&c.tip, 0.0), l.or(&c.turn, 0.0), 0.0]);
        let on = on.after(&turned);
        let leaning = on.leaning();
        // A unit of the stage along each way, where the body stands.
        let plane = |axis: usize, at: f32| {
            let way = lean(&leaning, [0, 1, 2].map(|i| (i == axis) as u8 as f32));
            let mut p = [0.0; 3];
            p[axis] = at;
            Plane {
                way,
                at: dot(way, on.put(p)),
            }
        };
        let said = [(&c.x, 1.0), (&c.y, -1.0), (&c.z, 1.0)];
        let planes: Vec<Plane> = said
            .iter()
            .enumerate()
            .filter_map(|(i, (n, way))| n.as_ref().map(|n| plane(i, l.num(n) * way)))
            .collect();
        match (planes.is_empty(), around) {
            (false, _) => Some(Blade { planes, tone }),
            (true, Some(b)) if tone.is_some() => Some(Blade { tone, ..b }),
            _ => None,
        }
    }

    // What is left of a thing, and the faces that were opened.
    pub fn cut(&self, t: &Thing) -> [Option<Thing>; 2] {
        let rows = t.place.0;
        let own = |p: &Plane| Plane {
            way: [0, 1, 2].map(|c| (0..3).map(|r| rows[r][c] * p.way[r]).sum()),
            at: p.at - dot(p.way, t.place.column(3)),
        };
        let planes: Vec<Plane> = self.planes.iter().map(own).collect();
        let c = cut(&t.mesh, &planes);
        let (tone, alpha) = self.tone.unwrap_or((t.skin.tone, 1.0));
        let rest = Thing {
            mesh: c.rest,
            ..t.clone()
        };
        let open = c.open.map(|mesh| Thing {
            mesh,
            place: t.place,
            // Nearly the same in any light, so that it reads as a flat colour.
            skin: Skin {
                tone,
                alpha: t.skin.alpha * alpha,
                glow: 0.86,
                rough: 1.0,
                ..Skin::default()
            },
            then: None,
        });
        [Some(rest).filter(|t| !t.mesh.faces.is_empty()), open]
    }

    // The way in which the open faces look.
    pub fn way(&self) -> P3 {
        unit(self.planes.iter().fold([0.0; 3], |a, p| add(a, p.way)))
    }
}

// Puts open faces that lie in larger ones in front of those. `all` are their numbers and the ways they look.
pub fn laid(things: &mut [Thing], all: &[(usize, P3)]) {
    let rooms: Vec<[P3; 2]> = all.iter().map(|(i, _)| things[*i].room()).collect();
    let wide = |[lo, hi]: &[P3; 2]| long([0, 1, 2].map(|i| hi[i] - lo[i]));
    let over = |a: &[P3; 2], b: &[P3; 2]| {
        (0..3).all(|i| a[0][i] < b[1][i] + STEP && b[0][i] < a[1][i] + STEP)
    };
    for (n, (i, way)) in all.iter().enumerate() {
        let own = &rooms[n];
        let larger = rooms
            .iter()
            .enumerate()
            .filter(|(k, r)| over(own, r) && (wide(r), n) > (wide(own), *k));
        let out = by(*way, larger.count() as f32 * STEP);
        things[*i].place = Place::at(out).after(&things[*i].place);
    }
}
