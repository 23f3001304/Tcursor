# src-tauri/src/export/looks/plan/written.rs

## written

```rust
pub fn written(t: &Told, own: Option<&Words>, page: Page, out: [f32; 2]) -> Option<Ink>
```

What a look puts on its sheet of ink: the letters of the word its effect has (`made/letters.md`), or else its text. `own` takes the place of that text, and `out` is the size of the picture in pixels.
