# src-tauri/src/export/looks/ink/pen/page.rs

The page that is drawn on and the box that cuts the drawing.

## Page

```rust
pub struct Page { pub size: [f32; 2], pub k: f32, pub on_window: Mat }
```

The sheet: its size in page units, how many pixels one unit is, and the way from the window's units to the page. The shorter side is 1080 units.

## Page::of

```rust
pub fn of(out: [f32; 2], on_window: Mat) -> Page
```

The page of a video of this size. `on_window` must already lead to page units, not to pixels.

## Clip

```rust
pub struct Clip { pub to: Turn, pub half: [f32; 2], pub round: f32 }
```

Only what lies in this rounded box is drawn. `to` leads from the page into the box, with 0, 0 in its middle, so the box may be turned on its own.

## Clip::of

```rust
pub fn of(at: &Turn, [x0, y0, x1, y1]: [f32; 4], round: f32) -> Clip
```

A clip to a box given in the place `at`.

## OPEN

The clip that cuts nothing.
