# src-tauri/src/export/looks/plan/haze.rs

What a look does by itself to its words and to the picture behind them, and how the user's `stand` changes that.

## HAZE

```rust
const HAZE: f32 = 0.7;
```

How strong a haze is that the look itself does not have, at full `dark`.

## HAZY

```rust
const HAZY: [&str; 3] = ["business", "text", "letters"];
```

The passes that blur and darken the picture behind their words.

## DARKEST

```rust
pub const DARKEST: f32 = 0.85;
```

The darkest a picture gets behind words.

## SOFTEST

```rust
pub const SOFTEST: f32 = 0.03;
```

The widest blur behind words, in picture heights.

## Told::stands

```rust
pub(super) fn stands(&mut self)
```

Moves the box of the words, `state.window`, the way `Look.stand` says. It runs right after the story, so everything that reads the box afterwards is already in the right place.

## Told::hazes

```rust
pub fn hazes(&self) -> bool
```

Whether the look darkens or blurs the picture behind its words by itself, in one of the passes of `HAZY`. For every other look with a `stand` the plan adds that pass.

## Told::haze

```rust
pub fn haze(&self) -> [f32; 2]
```

How dark and how soft the picture behind the words is, as the shaders take it: up to `DARKEST` and `SOFTEST`. `stand.dark` and `stand.soft` win over what the story said, and both come and go with the look.

## Told::seen

```rust
pub fn seen(&self) -> [f32; 2]
```

Opacity and brightness of the words, from the free text or from `stand`. The uniforms carry them as `cur.z` (how much is gone) and `cur2.y` (brightness minus 1), so 0 is the usual look; `seen()` in `common.wgsl` applies them.
