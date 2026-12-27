# src-tauri/src/edit/art/ready/icons/mod.rs

The Tabler icons (MIT, `LICENSE-Tabler.txt` beside this file). `icons.gz` holds one line for each: the name, a tab, and its SVG paths separated by `|`. Every icon is drawn in a square of 24 units. A name that ends in `-filled` is a solid sign, the others are drawn with lines.

## icons

```rust
fn icons() -> &'static BTreeMap<&'static str, &'static str>
```

Unpacked once, on the first use, and kept for the life of the app.

## icon

```rust
pub fn icon(name: &str) -> Option<impl Iterator<Item = &'static str>>
```

The paths of one icon.

## filled

```rust
pub fn filled(name: &str) -> bool
```

Whether it is filled instead of drawn with lines.

## find

```rust
pub fn find(words: &str, most: usize) -> Vec<&'static str>
```

Names that hold every one of the words, parted at anything that is no letter or digit. The exact name of the first word comes first, then names that begin with it, shorter before longer. No word gives nothing.
