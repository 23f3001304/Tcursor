# src-tauri/src/edit/art/tone.rs

How a colour of a drawing is written. A colour is `#rrggbb` or `#rgb`, or a name from the drawing's `tones` or from its style. Two more forms:

- `accent/0.4` is the colour with 40% opacity. The share is kept between 0 and 1.
- `accent>ink/0.3` is the colour 30% of the way from `accent` to `ink`, at full opacity. Without a share it is `ink`.

## Tone

```rust
pub type Tone = ([f32; 3], f32);
```

Red, green and blue from 0 to 1, and the opacity.

## short

```rust
fn short(hex: &str) -> Option<String>
```

`#abc` written out as `#aabbcc`.

## plain

A hex colour of three or six digits.

## Art::tone

```rust
pub fn tone(&self, said: &str) -> Option<Tone>
```

The colour that `said` means in this drawing, or `None` for an unknown name or a share that is no number.

## Art::named

```rust
fn named(&self, name: &str) -> Option<[f32; 3]>
```

A hex colour, else the drawing's own tone, else the tone of its style. An empty or unknown style counts as `night`. An own tone must be a hex colour: it cannot name another tone.
