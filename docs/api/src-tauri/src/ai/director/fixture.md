# src-tauri/src/ai/director/fixture.rs

Test only. What every test of the director works on.

## Seen

```rust
pub type Seen = Arc<Mutex<Vec<(bool, u32)>>>;
```

What the eyes were asked for: `true` for the draft, and the moment.

## FlatEyes

Eyes that see one flat colour and remember what they were asked for. An object is a disc around its first point, or its box, and then its corners are 12 round. At the right there is a card, which one point finds.

## caption

A caption whose words share its time evenly.

## workspace

```rust
pub fn workspace() -> (Workspace, Seen)
```

Thirty seconds of a 1920 x 1080 screen without a webcam: clicks at 5 s and 12 s, and one caption from 8 s to 10 s.
