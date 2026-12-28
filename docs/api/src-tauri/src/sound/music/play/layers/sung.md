# src-tauri/src/sound/music/play/layers/sung.rs

The tune, and the last chord.

## Player::singer

```rust
fn singer(&self) -> Singer
```

The singer for this layer.

## Player::tune

```rust
pub fn tune(&mut self, rhythms: &[&str])
```

Plays the tune. It begins the same way after every pause, so it is known again.

## Player::home

```rust
pub fn home(&mut self, now: Option<&Vec<i32>>)
```

Strikes the last chord and lets it ring.
