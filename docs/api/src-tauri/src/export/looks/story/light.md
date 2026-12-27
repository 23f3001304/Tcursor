# src-tauri/src/export/looks/story/light.rs

The stories of the light and background looks. Most are empty and live in their shader.

## LOOKS

```rust
pub const LOOKS: &[Gear] = ..;
```

## light

```rust
const fn light(key: &'static str) -> Gear
```

A gear with an empty story and a shader of the same name.

## sunlight

```rust
fn sunlight(n: &Now) -> State
```

Passes the chosen side to the shader as a flip.

## waves

```rust
fn waves(n: &Now) -> State
```

Asks for the moving sea in place of the wallpaper.

## day

```rust
fn day(n: &Now) -> State
```

Spreads one day of the shader over the whole block.
