# src-tauri/src/edit/words/finish.rs

Things done to the finished letters as one picture.

## Kind

```rust
pub enum Kind { Glow, Liquid, Glitch, Split, Ripple, Rays, Glass, Dots, Pixels, Lines, Long, Picture }
```

`picture` turns the letters into an opening onto the unblurred, undarkened picture.

## When

```rust
pub enum When { Always, Coming, Leaving, Ends, Bursts, Turns }
```

When a finish runs. `bursts` is short moments now and then, `turns` the moments at which one word or line gives way to the next (`show`).

## Finish

```rust
pub struct Finish { pub look: Kind, pub much: f32, pub when: When }
```

`much` is 0 to 1. Default: glow, 0.5, always.
