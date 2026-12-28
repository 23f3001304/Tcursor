# src-tauri/src/shoot/run/reach.rs

How a thing is reached: found, brought into the picture, aimed at.

## ROUNDS

```rust
const ROUNDS: usize = 3;
```

How often scrolling is corrected.

## Player::find

```rust
pub(super) fn find(&mut self, nth: usize, on: &str, want: Want, other: bool) -> Result<Found, String>
```

The thing of a step, from the rehearsal or looked for now.

## Player::keep

```rust
pub(super) fn keep(&mut self, nth: usize, f: &Found) -> Result<(), String>
```

Remembers it for filming.

## Player::now

```rust
fn now(&mut self, t: &Thing) -> Result<Thing, String>
```

The thing as it is now. An error when it is gone.

## Player::bring

```rust
pub(super) fn bring(&mut self, f: Found, always: bool) -> Result<Found, String>
```

Scrolls until the thing stands well in the picture.

## Player::aim

```rust
pub(super) fn aim(&mut self, f: &Found, seed: &str) -> Result<[f32; 2], String>
```

A point on the thing that is not covered.
