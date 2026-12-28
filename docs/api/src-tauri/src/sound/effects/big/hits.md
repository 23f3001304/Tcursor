# src-tauri/src/sound/effects/big/hits.rs

Low sounds that give weight.

## thump

```rust
fn thump(m: &Make, name: &str, n: usize, hz: f32, fall: f32) -> Vec<f32>
```

The deep part of all hits.

## finish

```rust
fn finish(dry: Vec<f32>, wet: f32, room: Room) -> Stereo
```

Puts a hit into its room and keeps the low end in the middle.

## hall

```rust
fn hall(secs: f32, dark: f32) -> Room
```

A large room.

## sub_drop

```rust
pub fn sub_drop(m: &Make) -> Stereo
```

`sub-drop`: a deep tone that falls out of hearing.

## low

```rust
pub fn low(m: &Make) -> Stereo
```

`low-hit`: for a title.

## gentle

```rust
pub fn gentle(m: &Make) -> Stereo
```

`soft-hit`: felt rather than heard.

## impact

```rust
pub fn impact(m: &Make) -> Stereo
```

`impact`: a large drum, metal and a hall.
