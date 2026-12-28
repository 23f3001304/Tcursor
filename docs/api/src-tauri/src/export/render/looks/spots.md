# src-tauri/src/export/render/looks/spots.rs

A spotlight that is for an object instead of the pointer.

## split

```rust
pub fn split(effects: &[EffectRegion], fx: &ClickFxSettings) -> (Vec<EffectRegion>, Vec<Look>)
```

Takes the spotlights that name an object out of the older effects and makes each a written effect for everything but it: the rest gets dark, and the object stays as it is. All others go on to follow the pointer.

## spot

```rust
fn spot(e: &EffectRegion, fx: &ClickFxSettings) -> Option<Look>
```

One of them as an effect, with its own darkness, its times and its soft edge.
