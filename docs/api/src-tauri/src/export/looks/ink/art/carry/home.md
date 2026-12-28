# src-tauri/src/export/looks/ink/art/carry/home.rs

The way of a part at the end of its drawing back into the recorded window, and what the others do meanwhile.

## goes_home

```rust
pub fn goes_home(art: &Art) -> Option<f32>
```

How many seconds before the end of a drawing everything has left but what turns into the recorded window again: the rest goes in the first half of its way, so it does not cover the window when that is back. `None` when nothing turns into it.

## sends_home

```rust
pub fn sends_home(p: &Part) -> bool
```

Whether something in a group turns into the window again while the group itself does not. The others in such a group leave by themselves.
