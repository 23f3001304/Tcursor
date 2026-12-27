# src-tauri/src/export/looks/ink/free/own/stuff.rs

The shader code for letter textures written as formulas.

## SHADER

```rust
const SHADER: &str = include_str!("../../../shaders/ink-own.wgsl");
```

The fixed part of the ink shader for textured letters.

## CALL

```rust
const CALL: &str = "(m.x, m.y, m.u, m.v, m.e, m.t, m.i, m.r, m.p)";
```

The arguments of a texture formula, in the order of `STUFF`.

## Made

```rust
struct Made { .. }
```

The functions of one texture and the expressions that call them.

## made

```rust
fn made(n: usize, s: &Stuff) -> Made
```

Turns texture `n` (1 the words, 2 the accent) into functions, with defaults for formulas that are not written.

## code

```rust
pub fn code(both: [&Stuff; 2]) -> Option<String>
```

The end of the ink shader for both textures, with functions that pick one by number. `None` when both are plain.
