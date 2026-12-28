# src-tauri/src/packs/place.rs

Where models lie.

## PICKED

```rust
const PICKED: &str = "TCursor models";
```

The folder of ours inside one that the user picked.

## OWN

```rust
const OWN: &str = "models";
```

The usual folder, beside the settings.

## KEPT

```rust
const KEPT: &str = "models.json";
```

The file that says which one it is.

## Kept

```rust
struct Kept { folder: Option<PathBuf> }
```

What is in that file.

## Place

```rust
pub struct Place { pub own: PathBuf }
```

The user's TCursor data, from which the rest follows. Tests have their own.

## Place::of_user

```rust
pub fn of_user() -> Self
```

The real one.

## Place::folder

```rust
pub fn folder(&self) -> PathBuf
```

Where models are, or will be.

## Place::picked

```rust
pub fn picked(&self, folder: &Path) -> PathBuf
```

Where they would lie if somebody picked this folder. Picking our own folder again changes nothing.

## Place::keep

```rust
pub fn keep(&self, folder: &Path) -> Result<(), String>
```

Writes down where they lie.

## folder

```rust
pub fn folder() -> PathBuf
```

The folder of the user.
