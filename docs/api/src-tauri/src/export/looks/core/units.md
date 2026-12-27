# src-tauri/src/export/looks/core/units.rs

The sizes a look is written in. A unit is chosen from the area of the window on screen, so a look has the same size on the window at any resolution.

## Units

```rust
pub struct Units { pub out: P2, pub win: P2, pub k: f32, pub mid: P2, pub corner: f32 }
```

`out` is the picture in px, `win` the window in units, `k` the px per unit, `mid` the middle of the window in px and `corner` its radius in units. A window at rest always has an area of 1334 by 750 units.

## View

```rust
pub struct View { pub zoom: f32, pub cx: f32, pub cy: f32 }
```

The camera's zoom and the point of the picture it looks at.

## Units::of

```rust
pub fn of(panel: RectF, corner_px: f32, out: (u32, u32)) -> Units
```

Units for a window that lies at `panel` in a picture of size `out`.

## Units::from_px

```rust
pub fn from_px(&self, p: P2) -> P2
```

A point of the picture in px as window units.

## Units::plane

```rust
pub fn plane(&self, p: &Pose, view: View) -> Mat
```

The matrix from window units to picture px for a window in pose `p`, seen through the zoom. With the flat pose and no zoom it puts the window exactly where the recording has it.
