# src-tauri/src/export/looks/ink/business/pointed/callout.rs

`callout`: a dot, a fine line and a label that says what you are looking at.

## tell

```rust
pub fn tell(n: &Now) -> State
```

The wall gets a little darker.

## Way

```rust
struct Way {
    label: [f32; 4],
    line: Vec<P2>,
    from: P2,
}
```

Where the label lies, the line to it, and the point it grows out of.

## way

```rust
fn way([x, y]: P2, [w, h]: P2, page: P2, right: bool) -> Way
```

On the wanted side if there is room, else on the other one. On a narrow page the label stands above or below the point.

## part

```rust
fn part(line: &[P2], p: f32) -> Vec<P2>
```

The first part of a line, `p` from 0 to 1.

## ink

```rust
pub fn ink(pen: &mut Pen, n: &Now, _: &State)
```

Dot, line and label, one after the other. Without words only the dot is left. Words that are read from the right end at the right of the label.
