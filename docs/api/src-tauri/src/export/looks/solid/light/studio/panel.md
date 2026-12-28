# src-tauri/src/export/looks/solid/light/studio/panel.rs

The sheets of light that are mirrored in what is glossy.

## Panel

```rust
pub struct Panel {
    pub axes: [P3; 3],
    half: [f32; 2],
    pub colour: P3,
}
```

A sheet of light somewhere around the scene: which way it hangs, how large it is and its colour.

## panel

```rust
pub fn panel(way: P3, up: P3, half: [f32; 2], colour: P3) -> Panel
```

A sheet in one way, upright towards `up`.

## Panel::mirrored

```rust
pub fn mirrored(&self, r: P3, wide: f32) -> f32
```

The share of what is mirrored in way `r` that shows the sheet. A rough surface sees it wide and faint.

## panels

```rust
pub fn panels(l: &Lamp, sky: [P3; 3], up: P3, studio: bool, put: &impl Fn(P3) -> P3) -> Vec<Panel>
```

The sheets around a scene in the colours of its room. A studio has a large card beside the eye as well, and a strip along the top from behind.
