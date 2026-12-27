# src-tauri/src/export/looks/solid/model/pose.rs

Where the parts of a model are at a moment, and how bones bend a body.

## Stand

```rust
pub struct Stand {
    pub at: P3,
    pub turn: Turn,
    pub size: P3,
    pub fixed: Option<Place>,
}
```

A place in the three parts that a clip moves on their own.

## Way

```rust
pub enum Way {
    Step,
    Line,
    Curve,
}
```

How a movement goes from one value to the next.

## Values

```rust
pub enum Values {
    At(Vec<P3>),
    Turn(Vec<Turn>),
    Size(Vec<P3>),
}
```

What moves: the place, the turn or the size.

## Track

```rust
pub struct Track {
    pub part: usize,
    pub way: Way,
    pub times: Vec<f32>,
    pub values: Values,
}
```

How one part moves in a clip. A curve has three values for each time: how it comes in, where it is and how it goes out.

## places

```rust
pub fn places(
    parts: &[Part],
    tracks: &[Track],
    t: f32,
    moved: &dyn Fn(&str) -> Option<Place>,
) -> Vec<Place>
```

Where every part is in the model.

### Behaviors

- `a_part_that_is_moved_takes_along_what_hangs_on_it`
- `a_clip_moves_in_steps_lines_or_curves_and_stops_at_its_ends`
- `a_turn_takes_the_shorter_way`

## bent

```rust
pub fn bent(mesh: &Mesh, joints: &[(usize, Place)], pull: &Pull, places: &[Place]) -> Mesh
```

A body bent by its bones.

### Behaviors

- `bones_bend_a_body`
