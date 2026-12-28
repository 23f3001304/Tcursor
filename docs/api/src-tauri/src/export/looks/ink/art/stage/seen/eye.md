# src-tauri/src/export/looks/ink/art/stage/seen/eye.rs

Where the eye of a stage is and what is sharp.

## Room

```rust
pub struct Room<'a> {
    pub root: &'a Place,
    pub mid: [f32; 2],
    pub size: [f32; 2],
    pub usual: Eye,
}
```

What the eye has to know of its stage: how its units lie in the scene, the point it looks at by default, how much of it can be seen, and the usual eye.

## eye

```rust
pub fn eye(said: Option<&Said>, l: &Live, room: &Room, cast: &Cast) -> Eye
```

The eye at this moment. It starts as the part says, goes from view to view, and drifts. A view on a part follows it wherever it moves, and comes so near that the part fills its `size`. On a long way the eye steps back a little.

## focus

```rust
pub fn focus(said: Option<&Said>, l: &Live, e: &Eye, room: &Room, cast: &Cast) -> Option<Focus>
```

What is sharp, when `focus` is above 0: a zone as deep as the thing, but at most 0.12 of the picture, and rather its front than its back.
