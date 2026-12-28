# src-tauri/src/export/looks/solid/draw/mod.rs

From a scene to a picture. The picture is cut into tiles that are drawn at the same time on all cores; no tile looks at another one, so the result does not depend on how many there are.

## Set

```rust
pub struct Set<'a> {
    pub scene: &'a Scene,
    pub view: View,
    pub seen: Vec<Seen>,
    pub studio: Studio,
    pub stuff: Vec<Stuff>,
    pub size: [usize; 2],
    pub window: Window,
    pub mirror: Option<Mirror>,
    pub grains: Vec<Option<(Grain, Place)>>,
}
```

Everything a tile needs to know.

## Set::grain

```rust
pub fn grain(&self, thing: u32, p: P3) -> f32
```

How much brighter or darker a thing is at a point, by its grain.

## Set::pictured

```rust
pub fn pictured(&self, id: Id) -> bool
```

Whether a picture lies on the thing that a face belongs to.

## Window

```rust
pub struct Window {
    pub from: [i32; 2],
    pub of: [usize; 2],
    pub fades: bool,
}
```

A part of a larger picture: which pixel of that is its first one, and how large all of it is. The floor of a studio can also be drawn beyond that, so `from` may be below 0. With `fades` light and shadows go out towards the border of the larger one.

## Window::border

```rust
pub fn border(&self, [x, y]: [usize; 2]) -> f32
```

1 inside the whole picture, down to 0 at its border. 1 everywhere without `fades`.

## Id

```rust
pub type Id = [u32; 2];
```

A face of a thing.

## Layer

```rust
pub struct Layer {
    pub pixels: Vec<u8>,
    pub fills: Vec<Fill>,
    pub shine: Vec<(usize, Vec<P3>)>,
}
```

What was drawn of a slice of the scene: its pixels, how it fills each of them, when it is not all of the scene, and the light that shines out of it, by tiles.

## picture

```rust
pub fn picture(scene: &Scene, w: usize, h: usize) -> Vec<u8>
```

The scene as one picture: red, green, blue and opacity, 8 bit each, with the opacity already in the colours.

The size is at most 8192 pixels a side. The bytes are the same on every run and with any number of threads. On 24 threads a scene of 70 000 faces takes about 20 ms at 900 by 900.

### Behaviors

- `the_picture_is_the_same_each_time_and_with_any_number_of_threads`
- `the_nearer_body_hides_the_other_one_in_any_order`
- `a_body_around_the_eye_is_cut_and_not_turned_inside_out`
- `a_spot_of_the_scene_is_found_on_the_picture`
- `a_scene_without_any_sense_still_gives_a_picture`
- `nothing_jumps_while_a_scene_turns_slowly`
- `light_does_not_go_through_what_is_out_of_focus_before_it`

With a `focus` the scene is drawn in three slices (`soft/mod.md`).

## part

```rust
pub fn part(scene: &Scene, w: usize, h: usize, window: Window) -> Vec<u8>
```

`w` times `h` pixels of a larger picture, the same as they are in that.
