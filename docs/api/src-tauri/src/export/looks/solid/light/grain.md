# src-tauri/src/export/looks/solid/light/grain.rs

What can be seen of a surface from close by, as a number for each point of the body, so that it needs no picture and no memory.

## Grain

```rust
pub enum Grain {
    None,
    Paper,
    Stone,
    Brushed,
}
```

`None` is smooth. `Paper` has fibres, `Stone` clouds, layers and small dark and bright grains, `Brushed` fine lines from the left to the right.

## Grain::at

```rust
pub fn at(self, p: P3, fine: f32) -> f32
```

How much brighter or darker the surface is at the point `p` of the body, around 1. What is smaller than two pixels (`fine` is how many pixels one unit has) is left out, so that it does not flicker.
