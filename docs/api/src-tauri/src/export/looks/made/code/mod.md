# src-tauri/src/export/looks/made/code/mod.rs

Writes the shader code for one part of a written effect. The result is placed behind the `made` section: the formula helpers, the `Here` struct and its filling (`here.rs`), one function per key of the part (`pixels.rs` or `sheets.rs`) and the fixed shader. `ink.wgsl` stands behind both kinds: it answers `ink_edge`, `ink_soft`, `ink_most` and `ink_mean` from the picture of the letters and its smaller copies.

## code

```rust
pub fn code(m: &Made, nth: usize) -> Result<String, String>
```

The code for part `nth`. The error is the message of the first wrong formula.

## functions

```rust
fn functions(read: &ReadPart, usual: &[(&str, &str)]) -> String
```

A function `m_<key>(h)` for each key: the written formula, or the default expression given for it. Colour formulas see the colour names, all others the place names.

## shows

```rust
fn shows(read: &ReadPart) -> &'static str
```

The default of `show`. An effect whose formulas use `p` or `k` handles its own coming and going and is fully shown; otherwise it fades with `p`.

## flag

```rust
fn flag(name: &str, v: bool) -> String
```

A WGSL boolean constant.
