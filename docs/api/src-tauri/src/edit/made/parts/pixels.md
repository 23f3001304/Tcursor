# src-tauri/src/edit/made/parts/pixels.rs

The part that works on every point of the picture.

## Beyond

```rust
pub enum Beyond { Stretch, Mirror, Repeat, Nothing }
```

What lies outside the picture when a formula looks there. Default `stretch`.

## Pixels

```rust
pub struct Pixels { pub with: String, pub words: bool, pub beyond: Beyond, pub x: String, /* more formulas */ }
```

All texts are formulas; an empty one leaves things as they are.

- `with`: named steps all of them may use, as in `a = fbm(x * 3, t); b = a * a`.
- `words`: work on the words of the text the effect is on, instead of the picture.
- `x`, `y`: where the picture for this point is taken from.
- `smear_x`, `smear_y`: blur along a line of this length. `split_x`, `split_y`: pull red and blue apart. `blur`: softness.
- `high`: a surface like glass or water; its slopes bend the picture by `bend` and catch light by `shine`.
- `red`, `green`, `blue`: the colour. `gain` multiplies all, `lift` adds to all.
- `paint` covers with a tone, `glow` adds light of it, `tone` (0 to 1) picks which.
- `show`: how much of all this is seen.
- `next`: how much of the next clip is there in a cut; `x2`, `y2` where it is taken from.

## Pixels::formulas

```rust
pub fn formulas(&self) -> [Given<'_>; 22]
```

Every formula with its key and stage. The colour ones are `red` to `show`; all others are place formulas. A test checks that a new field is listed here.
