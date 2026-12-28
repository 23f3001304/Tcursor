# src-tauri/src/export/looks/solid/last.rs

A small memory for slow results.

## Last

```rust
pub struct Last<K, V> {
    all: Mutex<VecDeque<(K, V)>>,
    most: usize,
}
```

The last results of something slow, for those who ask for the same again.

## Last::new

```rust
pub const fn new(most: usize) -> Last<K, V>
```

Holds at most so many.

## Last::of

```rust
pub fn of(&self, key: K, make: impl FnOnce(&K) -> V) -> V
```

The kept result, or a new one. Nobody has to wait while it is made.

## Same

```rust
pub struct Same(pub Arc<Mesh>);
```

A body that is only the same as itself.
