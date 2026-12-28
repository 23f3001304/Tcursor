# src-tauri/src/packs/mod.rs

Everything TCursor can download for this computer: models and the programs that run them. All of it is optional. The lists lie beside what uses them (`make/packs.md`, `objects/packs.md`, `asr/models.md`, `shoot/eyes/pack.md`); here is what they have in common.

## File

```rust
pub struct File { pub url: &'static str, pub to: &'static str, pub bytes: u64, pub sha256: &'static str, pub holds: &'static str }
```

One file in one fixed version. A zip names the program in it that is needed (`holds`), because a virus scanner may take that away again.

## File::zip

```rust
pub fn zip(&self) -> bool
```

Whether it is a zip.

## Pack

```rust
pub struct Pack { pub key: &'static str, pub files: &'static [File], pub needs: &'static [&'static Pack] }
```

Everything one thing needs. `needs` are packs without which it is of no use; they are fetched with it. Two packs may name the same file, which is then there once.

## ALL

```rust
pub static ALL: [&Pack; 11]
```

All of them, in the order of the page that shows them (`src/editor/shell/settings/models/ModelsSettings.md`). A test holds the names on that page to these keys.
