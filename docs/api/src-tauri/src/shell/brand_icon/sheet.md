# src-tauri/src/shell/brand_icon/sheet.rs

The pictures of the moving icon. `node tools/brand/build.mjs --alive` draws them into `src-tauri/icons/alive.png` from the logo
itself (`src/shared/brand/sunrise`), and has the same numbers.

## SIZE

```rust
pub const SIZE: u32 = 64;
```

The side of a picture: a taskbar at 200 percent.

## OPENING

```rust
pub const OPENING: Range<usize> = 0..52;
```

The opening of the logo.

## WAVES

```rust
pub const WAVES: Range<usize> = 52..124;
```

One round of the waves, six seconds, in which the sun rises and sets a little. Its last picture meets its first. Test:
`the_waves_go_round_without_a_jump_and_the_others_join_them`.

## HOP

```rust
pub const HOP: Range<usize> = 124..144;
```

The sun jumps out of the waves and falls back in.

## Sheet

```rust
pub struct Sheet(Vec<u8>);
```

## Sheet::open

```rust
pub fn open() -> Option<Self>
```

`None` when the file has not the size that the numbers here ask for.

## Sheet::picture

```rust
pub fn picture(&self, n: usize) -> Vec<u8>
```

One picture, cut out.

## recording

```rust
pub fn recording() -> Option<(Vec<u8>, u32)>
```

The red icon and its side: the logo at night with a glowing sun, so that a recording is told from the daylight icon at a
glance.

## scaled

```rust
pub fn scaled(px: Vec<u8>, from: u32, to: u32) -> Option<Vec<u8>>
```

A square picture in another size.
