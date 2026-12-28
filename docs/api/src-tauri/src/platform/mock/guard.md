# src-tauri/src/platform/mock/guard.rs

Keeps the real list of recordings as it was while a test stops a take.

## recents_path

```rust
fn recents_path() -> PathBuf
```

Where the list is.

## RecentsGuard

```rust
pub struct RecentsGuard(Option<Vec<u8>>, MutexGuard<'static, ()>)
```

Holds the list of before and puts it back when it is dropped.

## RecentsGuard::hold

```rust
pub fn hold() -> Self
```

Waits for its turn, because only one such test may run at a time.
