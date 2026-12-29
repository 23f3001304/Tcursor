# src-tauri/src/export/gpu/adapter.rs

Which graphics chip draws.

## small_chip

```rust
pub fn small_chip() -> bool
```

Only in tests: whether a trial was told with `TCURSOR_SMALL_CHIP` to keep off the card, for drawing and for writing video, because somebody else needs it.

## no_chip

```rust
fn no_chip() -> bool
```

Only in tests: whether `TCURSOR_NO_CHIP` asks to draw with the processor, the way a build machine without a card does. For finding out here what would fail there.

## power

```rust
fn power() -> wgpu::PowerPreference
```

The strong chip, except in such a trial.

## adapter

```rust
pub(super) fn adapter() -> Option<wgpu::Adapter>
```

The chip, through Vulkan when there is one. Asking every way at once would also start the slowest, which takes over a second.
