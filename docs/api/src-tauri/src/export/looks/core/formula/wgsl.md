# src-tauri/src/export/looks/core/formula/wgsl.rs

Writes a formula as a WGSL function that gives the same result as `eval.rs`. Each call becomes a `let` line of its own, so long formulas do not nest deeply. The functions it writes call `f_...` helpers from `help.wgsl`, and picture functions call `p_...` helpers that the surrounding shader has to provide (`made/code/ink.wgsl`, `words.wgsl` and `letters.wgsl` have those for the letters). The result of each step and of the whole formula is clamped to -1000000 and 1000000.

## HELP

```rust
pub const HELP: &str = include_str!("help.wgsl");
```

The helper functions every generated formula needs, once per shader.

## number

```rust
fn number(v: f32) -> String
```

A number as WGSL. Not finite becomes 0.

## around

```rust
fn around(values: usize) -> &'static str
```

Closes a picture call, adding a radius of 0 when none was written.

## write

```rust
fn write(n: &Node, names: &[String], lines: &mut Vec<String>) -> String
```

Adds the lines for one part and gives back the name or number that holds its value.

## Formula::wgsl

```rust
pub fn wgsl(&self, called: &str, names: &[&str]) -> String
```

A function named `called` with one `f32` argument per name, in their order.

## Formula::wgsl_of_here

```rust
pub fn wgsl_of_here(&self, called: &str, names: &[&str]) -> String
```

A function named `called` that takes one `Here` struct with a field `n_<name>` for each name. Used by written effects.

## listed

```rust
fn listed(lines: &[String], from: usize) -> String
```

The `let` lines added from position `from` on.

## help

```rust
pub fn help() -> String
```

`HELP` as a string to start a shader with.

## after

```rust
fn after(values: usize, one: &'static str) -> &'static str
```

The end of a call that takes a place and maybe a size around it, and gives back one channel of a colour.
