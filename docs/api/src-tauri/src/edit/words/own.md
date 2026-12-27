# src-tauri/src/edit/words/own.rs

The parts of a free text that are written as formulas, and the echo.

## Stuff

```rust
pub struct Stuff { pub look: String, pub tone: String, pub red: String, pub green: String, pub blue: String, pub light: String, pub high: String, pub cover: String, pub over: Over, pub scale: f32, pub speed: f32, pub bevel: f32, pub gloss: f32, pub metal: f32 }
```

What the letters are made of, worked out for each point of a letter. `tone` says where in the letters' colours the point lies, or `red`, `green`, `blue` give the colour. `high` is how far it stands out, `light` brightens or darkens, `cover` leaves holes. `bevel`, `gloss`, `metal` are 0 to 1. `look` is the ready-made texture it began with.

## STUFF

Names for `Stuff`: `x`, `y` in letter heights from the middle of what the texture covers, `u`, `v` 0 to 1 across it, `e` how far inside the letter, `t` seconds, `i` letter number, `r` its chance, `p` how much of it has come in.

## Stuff::formulas

The seven formulas with their keys.

## Stuff::plain

Whether there is nothing to work out: no formula and no bevel, gloss or metal.

## Play

```rust
pub struct Play { pub by: By, pub who: Who, pub around: Around, pub slot: bool, pub x: String, /* one formula per pose value */ }
```

A movement written as formulas, on top of the steps and waves.

## PLAY

Names for `Play`: `t` since the text began, `left` until it ends, `len` both; `i` of `n` the part's number, `k` the same 0 to 1, `r` its chance; `x`, `y` where it rests, in letter heights from the middle; `word`, `line`; `mx`, `my` the pointer and `cx`, `cy` the last click, seen from the part; `click` seconds since it; `pw` how wide the part is; `j` of `jn` the number of a letter in its word, or of a word in its line; `aw`, `ah` how large the whole text is; `pic_w`, `pic_h` the picture; `win_x`, `win_y`, `win_w`, `win_h` the middle and the size of the window, seen from the middle of the text; `eye` how far away the viewer is.

## Play::formulas

```rust
pub fn formulas(&self) -> [(&'static str, &str); 19]
```

INVARIANT: in the order of the numbers in `export/looks/ink/free/act/at.rs`.

## Warp

```rust
pub struct Warp { pub x: String, pub y: String }
```

How far each point of the finished text is pushed, in letter heights.

## Air

```rust
pub struct Air { pub tones: Vec<String>, pub tone: String, pub much: String, pub light: bool, pub front: bool }
```

Something drawn over the whole picture: per point, `tone` says where in `tones` its colour lies and `much` how much of it there is. `light` adds light instead of covering; `front` draws it in front of the letters.

## WARP

Names for `Warp`: `x`, `y` in letter heights from the middle of the text, `u`, `v` across the picture, `t`, `left`, `len`, `p`, and the pointer and the last click seen from the point: `mx`, `my`, `cx`, `cy`, `click`.

## AIR

The names of `WARP` plus `on` (1 on a letter) and `near` (falls from 1 to 0 around the letters).

## Echo

```rust
pub struct Echo { pub many: u32, pub x: f32, pub y: f32, pub z: f32, pub lag: f32, pub fade: f32, pub both: bool, pub hollow: bool }
```

Copies of the whole text, each `x`, `y`, `z` letter heights farther and `lag` seconds later. `fade` is how much weaker each is than the one before; `both` puts them on two sides. Default: none, but if `many` is set, outlines below and above.

## check

```rust
pub fn check(w: &Words) -> Result<(), String>
```

Reads every formula of the text. The first that fails is named (`play.x`, `ink.stuff.tone`) with the reason.
