# src-tauri/src/export/looks/ink/art/stage/seen/mod.rs

The scene of a stage at one moment: its eye, its light, its floor and its things.

## scene

```rust
pub fn scene(s: &Solid, l: &Live, room: &Room, mut fill: impl FnMut(&Live) -> Cast) -> (Scene, Cast)
```

`fill` puts everything in the stage for a time. With a `shutter` it is asked twice, for the middle and for the end of the time that the frame shows, and each thing gets its later place. What a cut has left or opened moves with its body only, because a cut that travels gives it new corners. The lamp stands in the room when the eye goes from view to view, otherwise it goes along with the eye.
