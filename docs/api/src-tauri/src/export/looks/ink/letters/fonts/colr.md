# src-tauri/src/export/looks/ink/letters/fonts/colr.rs

The colours of emoji: the tables COLR (version 0) and CPAL of Segoe UI Emoji. The font of Windows 11 has these flat layers next to the newer ones with gradients.

## Layer

```rust
pub struct Layer {
    pub id: u16,
    pub tone: [u8; 4],
}
```

One layer: the outline it fills, and its red, green, blue and opacity.

## read

```rust
fn read(id: u16) -> Option<Vec<Layer>>
```

The layers of one emoji, or `None` when it has none.

## layers

```rust
pub fn layers(id: u16) -> Vec<Layer>
```

The layers of an emoji, the lowest first. Empty for a letter without colours.

### Behaviors

- `emoji_have_layers_of_colour`
