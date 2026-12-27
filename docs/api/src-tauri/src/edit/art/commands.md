# src-tauri/src/edit/art/commands.rs

What the editor asks about a graphic while the user works on it. Nothing here reads or writes the project.

## MOST_ICONS

```rust
const MOST_ICONS: usize = 240;
```

## graphic_try

```rust
pub async fn graphic_try(art: Art, change: Value) -> Result<Art, String>
```

Lays a change over a drawing and returns the result, or the reason why it is refused. It runs `patched`, the same function the edit uses, so what it accepts will be kept.

## graphic_area

```rust
pub async fn graphic_area(art: Art, page: [f32; 2], window: [f32; 2]) -> [f32; 4]
```

The box the graphic takes at rest, as left, top, right, bottom from 0 to 1. `page` and `window` are the sizes of the picture and of the recorded window, in the same units. The box is measured on the window when `hold` is `window`, else on the page.

## Sign

```rust
pub struct Sign { name: &'static str, lines: Vec<&'static str> }
```

An icon with its outlines, each the `d` of an SVG path in a square of 24 units.

## graphic_icons

```rust
pub async fn graphic_icons(words: String) -> Vec<Sign>
```

Up to `MOST_ICONS` icons whose names hold all the words. No words give no icons.
