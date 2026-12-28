use super::light::grain::Grain;
use super::picture::Copy;
use super::place::{Place, P3};
use std::sync::{Arc, OnceLock};

// A body as triangles. `uv` is empty when no picture lies on it. The corners of a face go against
// the clock seen from outside. A `closed` body has no hole, so its inside is not looked for; of any
// other both sides are drawn.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Mesh {
    pub points: Vec<P3>,
    pub normals: Vec<P3>,
    pub uv: Vec<[f32; 2]>,
    pub faces: Vec<[u32; 3]>,
    pub closed: bool,
}

impl Mesh {
    // The smallest and the largest x, y and z.
    pub fn room(&self) -> [P3; 2] {
        room(self.points.iter().copied())
    }

    pub fn sound(&self) -> bool {
        let n = self.points.len();
        self.normals.len() == n
            && (self.uv.is_empty() || self.uv.len() == n)
            && self.faces.iter().flatten().all(|i| (*i as usize) < n)
    }
}

// Colours as a file has them: red, green, blue and opacity, which is not in the colours. Smaller
// copies are made the first time they are needed.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Picture {
    pub size: [u32; 2],
    pub data: Vec<u8>,
    // Whether it lies on something once. Any other begins again beyond its ends.
    pub(super) alone: bool,
    pub(super) smaller: OnceLock<Vec<Copy>>,
}

// What a body is made of. `tone` is the colour that is seen in good light. Everything else goes
// from 0 to 1 but `glow`: at 1 the body shows its own colour whatever the light is, as a screen
// does, and beyond that it shines and has a halo. `coat` is a layer of clear lacquer.
#[derive(Clone, Debug, PartialEq)]
pub struct Skin {
    pub tone: P3,
    pub rough: f32,
    pub metal: f32,
    pub glow: f32,
    pub alpha: f32,
    pub coat: f32,
    pub picture: Option<Arc<Picture>>,
    pub grain: Grain,
    // Where the picture is see-through, the body is as well. Otherwise its colour shows there.
    pub holes: bool,
}

impl Default for Skin {
    fn default() -> Self {
        Skin {
            tone: [0.8; 3],
            rough: 0.55,
            metal: 0.0,
            glow: 0.0,
            alpha: 1.0,
            coat: 0.0,
            picture: None,
            grain: Grain::None,
            holes: false,
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct Thing {
    pub mesh: Arc<Mesh>,
    pub place: Place,
    pub skin: Skin,
    // What it is and where at the end of the time that the picture shows, of which `place` is the middle. Missing
    // for something at rest.
    pub then: Option<(Arc<Mesh>, Place)>,
}

impl Thing {
    // The smallest and the largest x, y and z in the scene.
    pub fn room(&self) -> [P3; 2] {
        room(self.mesh.points.iter().map(|p| self.place.put(*p)))
    }
}

fn room(points: impl Iterator<Item = P3>) -> [P3; 2] {
    let start = [[f32::MAX; 3], [f32::MIN; 3]];
    points.fold(start, |[lo, hi], p| {
        [
            [0, 1, 2].map(|i| lo[i].min(p[i])),
            [0, 1, 2].map(|i| hi[i].max(p[i])),
        ]
    })
}

// Where it is seen from. The short side of the picture shows one unit at `zoom` 1, at the depth of
// `at`, which lies in the middle. `near` is the perspective: 0 for none, 1 for a wide lens close
// by. `turn` turns the front to the right, `tip` looks down on it, `roll` tilts the picture, all in
// degrees.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Eye {
    pub near: f32,
    pub turn: f32,
    pub tip: f32,
    pub roll: f32,
    pub zoom: f32,
    pub at: P3,
}

impl Default for Eye {
    fn default() -> Self {
        Eye {
            near: 0.45,
            turn: 0.0,
            tip: 0.0,
            roll: 0.0,
            zoom: 1.0,
            at: [0.0; 3],
        }
    }
}

// The light of a studio: one large soft lamp, a bright room around it and strips of light from
// behind. `turn` goes around the scene from the front, `up` is how high the lamp hangs, both in
// degrees. It stays where it is when the eye goes around, unless `with_eye` is on.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Lamp {
    pub turn: f32,
    pub up: f32,
    pub strength: f32,
    // From -1, cold, to 1, warm.
    pub warm: f32,
    // How large the lamp is: 0 gives hard shadows, 1 very wide ones.
    pub soft: f32,
    // How bright the room is, 1 as usual.
    pub fill: f32,
    pub rim: f32,
    // How dark what the lamp does not reach gets.
    pub shade: f32,
    // The colours of the room above, around and below.
    pub sky: [P3; 3],
    pub with_eye: bool,
}

impl Default for Lamp {
    fn default() -> Self {
        Lamp {
            turn: -34.0,
            up: 54.0,
            strength: 1.0,
            warm: 0.10,
            soft: 0.55,
            fill: 1.0,
            rim: 0.6,
            shade: 1.0,
            sky: [[0.94, 0.97, 1.0], [0.84, 0.86, 0.92], [0.84, 0.82, 0.81]],
            with_eye: true,
        }
    }
}

// A floor that is only seen where a shadow falls on it. `high` is its y.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ground {
    pub high: f32,
    pub tone: P3,
    pub alpha: f32,
    // With it the scene stands in a studio.
    pub cove: Option<Cove>,
}

// A floor of this colour that is seen and goes over into the wall behind it without a line. The lamp hangs close by,
// so that its light falls off. `mirror` is how clearly the things are seen in it, from 0 to 1.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Cove {
    pub tone: P3,
    pub mirror: f32,
}

impl Default for Ground {
    fn default() -> Self {
        Ground {
            high: 0.0,
            tone: [0.03, 0.05, 0.11],
            alpha: 0.6,
            cove: None,
        }
    }
}

// What lies as far away as `at` is sharp, and what is up to `deep` nearer or further, in short sides of the
// picture. All else gets soft, from 0, not at all, to 1.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Focus {
    pub at: P3,
    pub deep: f32,
    pub much: f32,
}

#[derive(Clone, Debug, Default)]
pub struct Scene {
    pub things: Vec<Thing>,
    pub eye: Eye,
    // Where the eye is at the end of the time that the picture shows, when it moves in it. `eye` is where it is
    // in the middle of that time.
    pub then: Option<Eye>,
    pub focus: Option<Focus>,
    pub lamp: Lamp,
    pub ground: Option<Ground>,
}
