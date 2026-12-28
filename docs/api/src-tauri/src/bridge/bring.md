# src-tauri/src/bridge/bring.rs

What a run left in its folder `out` comes to the shelf: stills and models as they are, a folder of pictures as a film.

## MOST

```rust
const MOST: usize = 8;
```

The most things one run brings to the shelf.

## ending

```rust
fn ending(p: &Path) -> String
```

The ending of a file in small letters.

## inside

```rust
fn inside(dir: &Path) -> Vec<PathBuf>
```

What lies in a folder, in order.

## see_through

```rust
fn see_through(png: &Path) -> bool
```

Whether a PNG has an alpha channel. What cannot be read counts as see-through.

## film

```rust
fn film(dir: &Path) -> Result<Option<PathBuf>, String>
```

Makes a folder of pictures into a film of 30 pictures a second. See-through pictures stay so; whole ones become a lighter film that the shelf keeps in full size.

## bring

```rust
pub(super) fn bring(out: &Path, shelf: &Path) -> Result<Vec<String>, String>
```

Puts everything that came out on the shelf. Other files than pictures, films and models are left behind.
