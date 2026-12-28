# src-tauri/src/sound/music/tone.rs

Brings the balance of low and high of a mix near to what people are used to.

## WANT

```rust
const WANT: [(f32, f32); 8] = ..;
```

What well mixed music has in each octave.

## octaves

```rust
fn octaves(x: &Stereo) -> [f32; 8]
```

What a sound has in each octave.

## balance

```rust
pub fn balance(x: &mut Stereo, dark: f32)
```

Moves it most of the way. The rest is the character of the style.
