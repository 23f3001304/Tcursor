# src-tauri/src/ai/director/check/sketched.rs

A film out of graphics that nobody has sketched.

## FILM

```rust
const FILM: usize = 3;
```

From how many graphics on it is a film.

## missing

```rust
pub fn missing(w: &Workspace) -> Vec<String>
```

One line when there is no storyboard, else nothing. `check` says it, and so does `apply` when it has just drawn.

## after

```rust
pub fn after(w: &Workspace, ops: &[Value]) -> String
```

The same on a line of its own, but only when one of the ops drew something.
