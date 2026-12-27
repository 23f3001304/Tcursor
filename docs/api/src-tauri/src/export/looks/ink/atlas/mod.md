# src-tauri/src/export/looks/ink/atlas/mod.rs

The letters as a picture of distances (one byte per texel, 128 on the edge of the letter). Edges stay sharp at any size and angle, and outlines and soft shadows come from the same picture.

An atlas holds every letter a drawing has asked for, also those that are not visible yet. It is made once for a set of letters and kept, so nothing is built while words move. Emoji lie in a second picture with their colours, and in the first one with the shape of all their layers, for rims and shadows.

## Grain

```rust
pub struct Grain {
    pub em: f32,
    pub reach: f32,
}
```

How finely a letter is kept: texels in one em, and how many texels around the edge the distances reach.

## GRAINS

```rust
pub const GRAINS: [Grain; 5] = ..;
```

Five steps, for letters of up to about 48, 90, 210, 420 and 750 pixels. A letter is never drawn at more than 1.7 times the size it is kept at, or its corners would go round.

## WIDE

```rust
pub const WIDE: u32 = 2048;
```

The width of every atlas in texels.

## HIGH

```rust
pub const HIGH: u32 = 8192;
```

The largest height. When the letters need more, they are kept more coarsely.

## grain

```rust
pub fn grain(px: f32) -> u8
```

The step for letters of this many pixels.

## picture_grain

```rust
pub fn picture_grain(px: f32) -> u8
```

The step for an emoji of this many pixels. Its picture is always kept larger than it is drawn, so it stays sharp.

## Cell

```rust
pub struct Cell {
    pub glyph: Glyph,
    pub grain: u8,
    pub picture: bool,
}
```

One letter at one step: its distances, or its picture if it is an emoji.

## Key

```rust
pub type Key = u64;
```

What a letter in an atlas is known by.

## key

```rust
pub fn key(&self) -> Key
```

One number for the letter, its step and which of the two it is. A cut of the variable font is part of it, marked by the top bit.

## reach

```rust
pub fn reach(&self) -> f32
```

How many texels around the edge the distances reach. 0 for the picture of an emoji.

## frame

```rust
pub fn frame(&self) -> [i32; 4]
```

The part of the plane it covers, in texels from the start of the baseline: x, y, width, height.

## Place

```rust
pub struct Place {
    pub on: [f32; 4],
    pub frame: [f32; 4],
    pub reach: f32,
}
```

Where a letter lies in the atlas, which box around its baseline that is, and how far the distances reach (both in ems).

## Sheet

```rust
pub struct Sheet {
    pub atlas: Arc<Atlas>,
    pub at: HashMap<Key, Place>,
}
```

An atlas and the places of its letters.

## sheet

```rust
pub fn sheet(cells: &HashMap<Key, Cell>) -> Arc<Sheet>
```

The atlas for these letters. Made at the first call, in parallel, then kept; the oldest are forgotten when all of them, with their emoji, take more than 96 MB.

The number `Atlas::id` follows from the letters alone. The renderer uploads the picture again only when the number changes.

### Behaviors

- `the_same_letters_are_drawn_only_once`
- `too_many_large_letters_get_a_coarser_grain`
- `an_emoji_is_kept_with_its_colours_and_as_a_shape`
- `letters_that_hang_together_have_one_edge`
- `a_very_long_joined_word_only_makes_itself_coarser`
