# src-tauri/src/export/looks/plan/window/shared.rs

Combines what several looks say about the one window.

## Shared

```rust
pub struct Shared { pub pose: Pose, pub slab: f32, pub back: f32, pub dark: f32, pub far: f32, pub sheen: f32, pub sheen_at: f32, pub drift: P2, pub hand: f32, pub lifted: f32, pub show: f32, pub posed: bool }
```

`posed` says the window has left its place and must be drawn anew.

## moves_window

```rust
pub fn moves_window(t: &Told) -> bool
```

Whether a look says anything about where the window is or how it looks there.

## share

```rust
pub fn share(all: &[(&Told, f32)], mid: P2) -> Shared
```

Each look comes with how much of it counts. The poses become one (`core/together.rs`), drifts add up, most other values take the largest, the place of the sheen is the mean of all sheens and the pointer takes the smallest. Change-overs are left out. A look that starts or ends must change nothing at that moment, so nothing here may jump when one is added at its rest.

## gathered

```rust
pub fn gathered(hits: &[Hit], win: P2, k: f32) -> Vec<Hit>
```

Clicks pulled most of the way to the middle of the window, as far as `k` says.

### Behaviours

`shared_tests.rs`.
