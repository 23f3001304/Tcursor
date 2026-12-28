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

## Stand

```rust
pub struct Stand {
    pub eye: Eye,
    deep: f32,
}
```

Where the eye is, and how far what it looks at reaches towards it and away from it.

## eye

```rust
pub fn eye(said: Option<&Said>, l: &Live, room: &Room, cast: &Cast) -> Stand
```

The eye at this moment. It starts as the part says, goes from view to view, and drifts. A view on a part follows it wherever it moves, and comes so near that the part fills its `size`. That counts that a near corner looks further out than a far one, and that the eye may look beside the part to leave room for labels. Of a group it is the middle of what is in it, in depth too. On a long way the eye steps back a little.

## focus

```rust
pub fn focus(said: Option<&Said>, l: &Live, on: &Stand, room: &Room, cast: &Cast) -> Option<Focus>
```

What is sharp, when `focus` is above 0: the part `sharp`, or what is looked at, as a whole, and what lies as far away as it.
