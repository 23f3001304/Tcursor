# src-tauri/src/export/looks/plan/numbers/rows.rs

The layout of the numbers block shared with the shaders.

## ROWS

```rust
pub const ROWS: usize = 91;
```

## U

```rust
pub struct U(pub [[f32; 4]; ROWS]);
```

The uniform buffer of one step. It must keep the same fields in the same order as `struct U` in `common.wgsl`.

## row

```rust
pub mod row
```

The index of each named field in `U`. Some fields take several rows.
