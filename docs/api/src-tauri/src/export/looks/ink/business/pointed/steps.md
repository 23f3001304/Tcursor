# src-tauri/src/export/looks/ink/business/pointed/steps.rs

`numbered-steps`: every click gets its number, and the first two get words.

## Step

```rust
struct Step<'a> {
    number: usize,
    words: &'a str,
    at: P2,
    age: f32,
    // How much of it is still there: it goes at the end, and when the next click is close by.
    left: f32,
}
```

One click with its number, its words and how much of it is still there.

## ink

```rust
pub fn ink(pen: &mut Pen, n: &Now, _: &State)
```

All clicks of the block, from `Now::clicks`. A number stays for about four seconds and leaves earlier when the next click is close by.

## draw

```rust
fn draw(pen: &mut Pen, s: &Step, r: f32, tone: Rgb)
```

The number above the click, or below it when there is no room, and its words on the side with more space.
