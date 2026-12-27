# src-tauri/src/export/looks/ink/letters/fonts/pictured.rs

A whole picture handled like an emoji: its own colours, no outline.

## PICTURED

```rust
pub const PICTURED: u8 = 252;
```

Stands in place of a font's number.

## LONG

```rust
pub const LONG: f32 = 4.5;
```

The longer side of a picture, in ems. At the finest grain it just fits into the atlas.

## SHARP

```rust
pub const SHARP: f32 = 2040.0;
```

The longest side of a picture that lies in the atlas pixel for pixel.

## FINEST

The pixels of an em at the finest grain.

## Kept

The pictures in a newer and an older half.

## HALF

```rust
const HALF: usize = 48;
```

The most pictures of one half, as many as can be seen within a few frames.

## HALF_BYTES

The most bytes of one half, 192 MB.

## number

```rust
pub fn number(name: &str) -> u32
```

A hash of a picture's name.

## pictured

```rust
pub fn pictured(name: &str, image: Arc<Image>) -> Glyph
```

The glyph of a picture, with its top left corner at the start of the baseline. INVARIANT: `name` stands for what can be seen in the picture, because the numbers of the atlases follow from it.

## sharp

```rust
pub fn sharp(name: &str, image: Arc<Image>) -> Glyph
```

A picture that was made at the size it is shown at, kept pixel for pixel. A larger one than `SHARP` goes as `pictured` does.

## stored

Keeps the picture and gives its glyph at so many ems a pixel.

## image_of

The picture of a number.
