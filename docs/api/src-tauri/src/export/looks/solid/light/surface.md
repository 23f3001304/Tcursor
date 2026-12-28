# src-tauri/src/export/looks/solid/light/surface.rs

What a material makes of the light that reaches it.

## Stuff

```rust
pub struct Stuff {
    pub tone: P3,
    pub rough: f32,
    pub metal: f32,
    pub glow: f32,
    pub alpha: f32,
    pub coat: f32,
    pub here: f32,
    pub clear: bool,
}
```

What a surface is made of, in the terms of light.

## Stuff::of

```rust
pub fn of(s: &Skin) -> Stuff
```

The material of a skin, with every number put where it belongs.

## Stuff::even

```rust
pub fn even(&self) -> f32
```

How much the way of the surface may differ over a few pixels, as a cosine, for its colour to go evenly between them. A mirror needs more care than something matt.

## colour

```rust
pub fn colour(s: &Studio, m: &Stuff, [at, n, to_eye]: [P3; 3], bend: f32, sight: &Sight) -> [f32; 4]
```

The colour of a point as a screen shows it, with the opacity in it. The three points are where it is, which way it looks and the way to the eye. `bend` is how fast the surface turns here.
