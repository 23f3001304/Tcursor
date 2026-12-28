# src-tauri/src/export/looks/solid/scene.rs

What a scene is made of. Everything here has a default, so a caller only writes what it changes.

## Mesh

```rust
pub struct Mesh {
    pub points: Vec<P3>,
    pub normals: Vec<P3>,
    pub uv: Vec<[f32; 2]>,
    pub faces: Vec<[u32; 3]>,
    pub closed: bool,
}
```

A body as triangles. `uv` is empty when no picture lies on it. The corners of a face go against the clock seen from outside. A `closed` body has no hole, so its inside is not looked for; of any other both sides are drawn.

## Mesh::room

```rust
pub fn room(&self) -> [P3; 2]
```

The smallest and the largest x, y and z.

## Mesh::sound

```rust
pub fn sound(&self) -> bool
```

Whether every corner that a face names is there and has a normal. Any other mesh is not drawn.

## Picture

```rust
pub struct Picture {
    pub size: [u32; 2],
    pub data: Vec<u8>,
    pub(super) alone: bool,
    pub(super) smaller: OnceLock<Vec<Copy>>,
}
```

Colours as a file has them: red, green, blue and opacity, which is not in the colours. Smaller copies are made the first time they are needed. `alone` is a picture that lies on something once; any other begins again beyond its ends.

### Behaviors

- `a_picture_lies_upright_on_a_card`

## Skin

```rust
pub struct Skin {
    pub tone: P3,
    pub rough: f32,
    pub metal: f32,
    pub glow: f32,
    pub alpha: f32,
    pub coat: f32,
    pub picture: Option<Arc<Picture>>,
    pub grain: Grain,
    pub holes: bool,
}
```

What a body is made of. `tone` is the colour that is seen in good light. Everything else goes from 0 to 1 but `glow`: at 1 the body shows its own colour whatever the light is, as a screen does, and beyond that it shines and has a halo. `coat` is a layer of clear lacquer.

- Clay: `rough` 0.6 to 0.9.
- Plastic: `rough` 0.4 with `coat` 0.5 to 1.
- Glass: `alpha` 0.2 to 0.4, `rough` below 0.1. It does not bend what is behind it.
- Metal: `metal` 1, `rough` 0.1 to 0.35.
- A screen or a label that keeps its colours: `glow` 1.
- A lamp: `glow` 1.5 to 3.

### Behaviors

- `a_colour_stays_the_one_that_was_asked_for`
- `something_that_glows_shows_its_own_colour_from_everywhere`
- `holes_in_a_picture_are_holes_in_the_body`
- `a_light_has_a_halo`
- `opacity_lies_in_the_colours`

`grain` is what can be seen of the surface from close by (`light/grain.md`).

## Thing

```rust
pub struct Thing {
    pub mesh: Arc<Mesh>,
    pub place: Place,
    pub skin: Skin,
    pub then: Option<(Arc<Mesh>, Place)>,
}
```

A body with its place in the scene and its material.

`then` is what it is and where at the end of the time that the picture shows, of which `place` is the middle.

## Thing::room

```rust
pub fn room(&self) -> [P3; 2]
```

The smallest and the largest x, y and z in the scene.

## Eye

```rust
pub struct Eye {
    pub near: f32,
    pub turn: f32,
    pub tip: f32,
    pub roll: f32,
    pub zoom: f32,
    pub at: P3,
}
```

Where it is seen from. The short side of the picture shows one unit at `zoom` 1, at the depth of `at`, which lies in the middle. `near` is the perspective: 0 for none, 1 for a wide lens close by. `turn` turns the front to the right, `tip` looks down on it, `roll` tilts the picture, all in degrees.

## Lamp

```rust
pub struct Lamp {
    pub turn: f32,
    pub up: f32,
    pub strength: f32,
    pub warm: f32,
    pub soft: f32,
    pub fill: f32,
    pub rim: f32,
    pub shade: f32,
    pub sky: [P3; 3],
    pub with_eye: bool,
}
```

The light of a studio: one large soft lamp, a bright room around it and strips of light from behind. `turn` goes around the scene from the front, `up` is how high the lamp hangs, both in degrees. It stays where it is when the eye goes around, unless `with_eye` is on.

## Ground

```rust
pub struct Ground {
    pub high: f32,
    pub tone: P3,
    pub alpha: f32,
    pub cove: Option<Cove>,
}
```

A floor that is only seen where a shadow falls on it. `high` is its y.

`alpha` is how dark the darkest shadow gets, `tone` its colour.

### Behaviors

- `a_floor_is_only_seen_where_a_shadow_falls`

With a `cove` it is seen everywhere, and the scene stands in a studio.

## Cove

```rust
pub struct Cove {
    pub tone: P3,
    pub mirror: f32,
}
```

A floor of this colour that goes over into the wall behind it without a line. The lamp hangs close by, so that its light falls off. `mirror` is how clearly the things are seen in it, from 0 to 1.

## Focus

```rust
pub struct Focus {
    pub at: P3,
    pub deep: f32,
    pub much: f32,
}
```

What lies as far away as `at` is sharp, and what is up to `deep` nearer or further. All else gets soft, from 0, not at all, to 1.

## Scene

```rust
pub struct Scene {
    pub things: Vec<Thing>,
    pub eye: Eye,
    pub then: Option<Eye>,
    pub focus: Option<Focus>,
    pub lamp: Lamp,
    pub ground: Option<Ground>,
}
```

Everything in one picture.

`then` is where the eye is at the end of the time that the picture shows, when it moves in it.
