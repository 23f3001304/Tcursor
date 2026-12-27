# src-tauri/src/export/looks/plan/numbers/dusk.rs

Several looks that each darken everything around a part of their own: how they share the dark.

## Lit

```rust
pub struct Lit { pub rect: [f32; 4], pub corner: f32, pub edge: [f32; 2], pub on: f32 }
```

A part that stays as bright as it is, in window units. `edge` is where its soft edge starts and ends, measured from the box.

## Dusk

```rust
pub struct Dusk { pub dark: f32, pub lit: Option<Lit> }
```

What one look does to the light.

## of

```rust
pub fn of(t: &Told) -> Dusk
```

The same amounts as in the shaders of these looks. A look that lifts its part keeps the place bright where that part floats. Neon keeps nothing bright, because its part belongs to the night.

## Light

```rust
pub struct Light(f32);
```

How bright the surroundings are after the looks so far, from `Light::DAY`.

## Light::there

```rust
pub fn there(&mut self, dark: f32) -> f32
```

How much of its darkness the next look must leave out, because it is there already. All of them together are then as dark as the strongest one alone, in any order.

## write

```rust
pub fn write(u: &mut U, there: f32, keep: impl Iterator<Item = Lit>)
```

Writes both where `dusk()` in `parts.wgsl` reads them. The bright parts lie where other looks have their cards, so there is room for eight.

### Behaviours

`dusk_tests.rs`.
