# src-tauri/src/export/looks/ink/letters/text/air.rs

How far apart words and letters stay when a text is set close.

## AIR

```rust
const AIR: f32 = 0.22;
```

The least space between two words, in ems, when their font has that much.

## SLIT

```rust
const SLIT: f32 = 0.028;
```

The least room between the ink of two letters, in ems, unless they reach over each other in their font.

## MEET

```rust
const MEET: f32 = 0.012;
```

How far the ink of two letters may reach over each other in the font and still be moved apart. The heaviest cuts are spaced so close that the foot of an A meets the letter next to it.

## aired

```rust
pub fn aired(gap: f32, track: f32) -> f32
```

The gap in front of a word. With letters set close it stays as wide as the font has it, up to `AIR`. Otherwise a line reads as one long word.

## Text::air

```rust
pub fn air(&mut self)
```

Keeps the words of a text apart, and the letters that would touch each other. Only words drawn in graphics use it, so older looks keep their setting.

## Text::part

```rust
fn part(&mut self, word: usize, track: f32) -> f32
```

Moves the letters of a word that would touch each other apart and answers how much wider the word gets.
