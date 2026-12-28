# src-tauri/src/export/looks/core/formula/mod.rs

A small expression language for movement, textures and written effects. A person or a model writes a formula such as `sin(t * 3 - i * 0.4) * 0.2`. It has numbers, the names the caller gives, `pi`, `tau`, the functions of `FUNS`, and named steps (`d = length(x, y); fill(d - 0.2)`). There are no loops and no memory, so every formula ends.

One formula can run in two places. `eval.rs` and `more.rs` work it out on the CPU, for example for each letter of a text. `wgsl.rs` writes the same calculation as shader code, for each pixel or corner, and uses the helper functions of `help.wgsl`. Both must give the same result, so a change to a function goes into both. `gpu_tests.rs` compares them.

The names are positions: `Node::Name(i)` is the `i`th name the formula was read with, and the steps count on after them. Evaluate and generate code with the same name list in the same order.

## Node

```rust
pub enum Node {
    Num(f32),
    Name(usize),
    Call(Fun, Vec<Node>),
}
```

One part of a formula as a tree: a number, a name by its position, or a function with its values.

## Formula

```rust
pub struct Formula {
    pub steps: Vec<(String, Node)>,
    pub top: Node,
}
```

The named steps in the order they were written, and the result. A step can use the names and the steps before it.

## MAX_LONG

```rust
pub const MAX_LONG: usize = 600;
```

The longest text that is read, in bytes.

## MAX_PARTS

```rust
pub const MAX_PARTS: usize = 260;
```

The most work one formula may ask for. Each function call counts 1, `noise` 3, `cells` and `cell` 9, `fbm` and the `ink_…` functions 12.

## MAX_DEEP

```rust
pub const MAX_DEEP: usize = 40;
```

How deep brackets and signs may be nested.

## MAX_OWN

```rust
pub const MAX_OWN: usize = 12;
```

The most named steps.

## Formula::read

```rust
pub fn read(text: &str, names: &[&str]) -> Result<Formula, String>
```

Reads a formula that may use `names`. The error is a sentence that says what is wrong, meant to be shown to whoever wrote it.

## Formula::seeing

```rust
pub fn seeing(text: &str, names: &[&str]) -> Result<Formula, String>
```

Like `read`, and also allows the functions of `PICTURE`, which ask what a picture shows. Only a shader can work those out.

## Formula::uses

```rust
pub fn uses(&self, name: usize) -> bool
```

Whether any step or the result reads the name at this position.

## Formula::drawing

```rust
pub fn drawing(text: &str, names: &[&str]) -> Result<Formula, String>
```

Like `read`, and also allows what only a drawing knows: the functions of `DRAWING` and the words of `TABLE`, which ask for its table and its sheet. `Formula::reading` works it out.

## KEPT

```rust
const KEPT: usize = 1200;
```

How many formulas of one kind are remembered. Beyond that all of them are forgotten and read again.

## kept

```rust
fn kept(text: &str, which: (usize, u64), read: impl Fn() -> Result<Formula, String>) -> Read
```

A formula from the memory, or read now. `which` stands for the names it was read with. One that is known already is found without a copy of its text, as a drawing asks for thousands of them in every frame.

## known

```rust
pub fn known(text: &str, names: &'static [&'static str]) -> Read
```

`read` with that memory, for code that asks every frame. `None` when the text is empty or wrong.

## drawn

```rust
pub fn drawn(text: &str, which: u64, names: impl Fn() -> Vec<String>) -> Read
```

`drawing` with the same memory. `which` is a number for the names, because a drawing has some of its own (its beats). `names` is only asked when the formula is new.

## table

What stands in the table of a drawing. See `table.md`.
