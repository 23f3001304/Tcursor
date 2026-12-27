# src-tauri/src/export/looks/ink/art/stage/body/figure.rs

A 3D model as a part of a stage.

## act

```rust
pub fn act(m: &Figure, name: &str) -> Option<usize>
```

The movement of that name, else the first whose name holds it. Case does not count.

## joint

What `joints` says for a part of the model, by name, case not counted.

## things

```rust
pub fn things(p: &Part, l: &Live, at: Frame, t: f32) -> Vec<Thing>
```

The model at second `t` of its movement, which begins again at its end. It is as large as fits into the box and stands on the lower edge. `joints` moves its parts, in units of the stage and degrees. `fill` replaces its colours and pictures, `stuff` its stuff. An asset that is gone gives nothing.
