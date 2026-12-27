# src-tauri/src/export/looks/solid/model/mod.rs

Reads a 3D file and moves what is in it.

It reads `.glb`, `.gltf` and `.obj` with `.mtl`: bodies, the tree of parts with their names, colour, roughness, metal, lacquer, glass and light, the colour picture, bones, and movements of parts in steps, lines and curves.

Not read: files packed with Draco or meshopt and KTX2 pictures (each has its own sentence for the user), shapes that change by themselves (morph targets), a second set of picture coordinates and normal pictures. Pictures for roughness and metal count with their middle.

A file may have 256 MB, 3 million corners, 8192 parts, 4096 bodies and 256 pictures of at most 8192 pixels a side and 100 million pixels together.

## Part

```rust
pub struct Part {
    pub name: String,
    pub on: Option<usize>,
    rest: pose::Stand,
}
```

A part of a model with its own place, as its maker named it. Every part comes after the one it hangs on.

## Clip

```rust
pub struct Clip {
    pub name: String,
    pub secs: f32,
    tracks: Vec<Track>,
}
```

A movement that comes with the file.

## Model

```rust
pub struct Model {
    pub parts: Vec<Part>,
    pub clips: Vec<Clip>,
    bodies: Vec<Body>,
}
```

A 3D file that was read: a character, a product or a scene.

## More

```rust
pub type More<'a> = &'a dyn Fn(&str) -> Option<Vec<u8>>;
```

Gives another file that lies next to the first one, by its name.

## Decode

```rust
pub type Decode<'a> = &'a dyn Fn(&[u8]) -> Option<Picture>;
```

Makes a picture of a file that is not a PNG.

## read

```rust
pub fn read(bytes: &[u8], name: &str, more: More, decode: Decode) -> Result<Model, String>
```

The bytes come from anywhere. Whatever is in them, this gives a model that is safe to draw or one sentence that says what is wrong.

### Behaviors

- `a_file_gives_its_parts_with_names_and_places`
- `a_picture_comes_from_inside_the_file_or_from_the_one_who_asks`
- `an_obj_file_brings_its_colours_and_pictures`

## Model::things

```rust
pub fn things(
    &self,
    clip: Option<usize>,
    t: f32,
    moved: &dyn Fn(&str) -> Option<Place>,
) -> Vec<Thing>
```

The bodies as they stand at `t` seconds of a clip, or at rest. `moved` puts a part somewhere else by its name: that move happens in the part's own axes around its own middle, and everything that hangs on the part goes with it. Before the start and after the end of a clip it stands still.

A clip does not start again by itself: give `t` modulo `secs` for one that goes on. A model with bones costs about 1 ms for 30 000 faces, any other one nothing.

## Model::fitted

```rust
pub fn fitted(&self) -> Place
```

The place that puts the model in the middle and makes it one unit high. A wide one gets smaller, so that it is never wider or deeper than 1.6.

### Behaviors

- `a_fitted_model_is_in_the_middle_and_one_unit_high`
