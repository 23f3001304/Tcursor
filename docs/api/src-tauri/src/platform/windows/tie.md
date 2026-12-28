# src-tauri/src/platform/windows/tie.rs

Ties a program that TCursor started to TCursor, through a job object of Windows.

## Tie

```rust
pub struct Tie(HANDLE)
```

The tie. When it is dropped, or TCursor ends in whatever way, the other program ends with all it started.

## Tie::to

```rust
pub fn to(child: &Child) -> Option<Self>
```

Ties a program that was just started. `None` when Windows does not allow it.
