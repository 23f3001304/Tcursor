# src-tauri/src/objects/find/follow/boxed.rs

Follows a card or a button without a model.

## Boxed

```rust
pub struct Boxed<'a> { pub out: &'a mut Writer, pub size: (i32, i32), pub rect: [f32; 4], pub follower: Option<Follower> }
```

Where the box was drawn, and who follows it.

## Boxed::grey

```rust
fn grey<'p>(&self, px: &'p [u8]) -> Grey<'p>
```

A picture as the follower takes it.
