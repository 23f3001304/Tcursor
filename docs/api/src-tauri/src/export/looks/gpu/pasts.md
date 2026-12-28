# src-tauri/src/export/looks/gpu/pasts.rs

The earlier pictures of effects that look back, on the graphics card. Each effect has a ring of 14 pictures of at most 1440 pixels on the long side, which is 65 MB. At most four rings exist at a time, and one that was not used for 240 pictures is given back.

## Pasts

```rust
pub struct Pasts { .. }
```

The rings and a counter of the pictures drawn.

## small

```rust
fn small((w, h): (u32, u32)) -> (u32, u32)
```

The size the pictures are kept in.

## Pasts::next

```rust
pub fn next(&mut self)
```

Called for every picture. Forgets rings nobody used for a while.

## Pasts::forget

```rust
pub fn forget(&mut self)
```

Throws all of them away: before a jump in the film they would show the wrong time.

## Pasts::shrink

```rust
pub fn shrink(&self, out: (u32, u32)) -> f32
```

How much larger the film is than the kept pictures.

## Pasts::of

```rust
pub fn of(&self, p: &Past) -> Option<Arc<TextureView>>
```

The ring of an effect, for its shader.

## Pasts::wanted

```rust
pub fn wanted(&mut self, p: &Past) -> Vec<&TextureView>
```

The layers this picture has to go to: none most of the time, one when a new number begins. Numbers that were never drawn, because the player was late or the effect has only begun, get the same picture.

## Chain::give

```rust
pub fn give(&mut self, r: Reg)
```

Gives a picture back that was only drawn to be remembered.

## Chain::forget_pasts

```rust
pub fn forget_pasts(&mut self)
```

What an effect remembers belongs to the run of pictures it was made in.

## Chain::remember

```rust
pub(super) fn remember(&mut self, enc: &mut CommandEncoder, p: &Past, last: &Reg)
```

Copies the picture an effect begins with into its ring.

## ring

```rust
fn ring(device: &wgpu::Device, (width, height): (u32, u32), who: u64) -> Ring
```

A new ring with a view of every layer and one of them all.
