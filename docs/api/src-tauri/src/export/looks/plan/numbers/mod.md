# src-tauri/src/export/looks/plan/numbers/mod.rs

Fills the block of numbers a shader reads for one step.

## Geo

```rust
pub struct Geo { pub units: Units, pub view: View, pub pointer: P2, pub was: Option<(View, P2)>, pub secs: f32 }
```

Where the window and zoom are in this frame, and where they were a shutter ago.

## Role

```rust
pub struct Role { pub inside: bool, pub bare: bool, pub pen: bool, pub free: bool, pub inner: bool }
```

What a pass is for. `inside` draws a shape that the zoom is applied to last, `bare` leaves out the window, `pen` lets the pass paint the pointer `free` makes a shape of the whole picture and `inner` is for a shape that another one will hold: the window is as large as the picture allows.

## close

```rust
fn close(n: &Units) -> View
```

The zoom that makes the window that large.

## whole

```rust
fn whole(out: P2) -> (Units, View)
```

Units for a `free` pass: an unzoomed window that is 0.8 of the picture each way.

## numbers

```rust
pub fn numbers(geo: &Geo, told: Option<&Told>, all: &Shared, role: Role) -> U
```

All rows for one step: the matrices and shared values of the window, and the look's own values when `told` is given. A `free` pass uses the look's `stand` pose, not the shared one.

## sea

```rust
pub fn sea(geo: &Geo, t: &Told) -> U
```

The numbers of the moving sea: how high the sun is and the clock of the waves.

## pull_in

```rust
pub fn pull_in(t: &mut Told, win: P2, k: f32)
```

Gathers a look's clicks around the middle of the window, for when the window has flown away. `k` says how far it has.
