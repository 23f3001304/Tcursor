# src-tauri/src/export/looks/gpu/shapes/mod.rs

The shapes of objects on the graphics card. Every frame they are laid on the window's picture once, and then they go through every step that moves the window: a flat window, a tilted one, a mesh, a change-over. So one place knows how an effect is kept inside or outside of an object, and no effect has to know about it.

- `lay.rs` puts them there, `carry.rs` takes them along, `part.rs` mixes, `hole.rs` takes an object out of a picture.

## Lay

```rust
pub struct Lay { pub u: Box<U>, pub sheet: Option<Points>, pub on_window: Option<(u32, u32)> }
```

One object of a frame: the numbers, and the points of its shape when it is more than a box.

## Points

```rust
pub type Points = ((u64, u32), (u32, u32), Arc<Vec<u8>>)
```

Which shape it is, its size, and how much of it there is at each point.

## Found

```rust
pub struct Found { key: (u64, u32), on: Reg }
```

One that is on the graphics card, with smaller copies.

## Casts

```rust
pub struct Casts { pub now: Vec<Place>, under: Vec<Place>, inner: Vec<Place>, sheets: Vec<Option<Reg>> }
```

Where the objects are now. `under` and `inner` are for windows that are drawn inside another picture first.

## Chain::give

```rust
pub(in crate::export::looks::gpu) fn give(&mut self, r: Place)
```

Hands a sheet back once nobody else uses it.

## Chain::pass_over

```rust
fn pass_over(&mut self, enc: &mut CommandEncoder, fs: &'static str, u: &U, pics: [Option<&TextureView>; 3], hand: Option<&TextureView>, (to, format): Onto)
```

One full pass of `only.wgsl` on any target. The window's picture is not bound, so it may be the target.

## Chain::only

```rust
fn only(&mut self, enc: &mut CommandEncoder, fs: &'static str, u: &U, pics: [Option<&TextureView>; 3], hand: Option<&TextureView>) -> Reg
```

The same over the whole picture, on a sheet from the pool.

## Chain::casts_done

```rust
pub(in crate::export::looks::gpu) fn casts_done(&mut self, plan: &Plan, casts: Casts)
```

Keeps where the objects were in the end: a change-over that starts here needs it.
