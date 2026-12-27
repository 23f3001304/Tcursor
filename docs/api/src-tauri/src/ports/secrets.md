# src-tauri/src/ports/secrets.rs

Keeping a secret such as a key.

## Secret

A text that cannot be printed by accident: its `Debug` says `Secret(hidden)`, and it has no `Display` and no `Serialize`.

## new

```rust
pub fn new(text: &str) -> Option<Secret>
```

Without the spaces around it. `None` when nothing is left.

## reveal

The text itself. Only for the one place that hands it to the service it belongs to, and for the store that keeps it.

## fmt

Prints that something is hidden.

## SecretPort

```rust
pub trait SecretPort: Send + Sync {
    fn get(&self, name: &str) -> Option<Secret>;
    fn put(&self, name: &str, secret: &Secret) -> Result<(), String>;
    fn forget(&self, name: &str) -> Result<(), String>;
}
```

Where secrets are kept: by the system, for this user, never in a file of ours. Forgetting one that is not there is no error.

## fake

Test only. `FakeSecrets` keeps them in memory, so that no test touches the real store.
