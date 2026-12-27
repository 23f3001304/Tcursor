# src-tauri/src/export/looks/core/opts.rs

The settings of one look as a story and a shader read them: the user's choice, or the catalogue's value.

## Opts

```rust
pub struct Opts<'a> { pub entry: &'a Entry, pub set: &'a BTreeMap<String, LookValue> }
```

A chosen value that does not fit its setting counts as not chosen.

## rgb

```rust
pub fn rgb(hex: &str) -> Option<[f32; 3]>
```

Reads `#rrggbb` into numbers from 0 to 1. Anything else gives `None`.

## Opts::pick

```rust
pub fn pick(&self, key: &str) -> usize
```

The index of the chosen choice. 0 when the look has no such setting.

## Opts::amount

```rust
pub fn amount(&self, key: &str) -> f32
```

The number of an amount setting. 0.5 when the look has no such setting.

## Opts::words

```rust
pub fn words(&self, key: &str) -> &'a str
```

The text value of a setting, or an empty string.

## Opts::numbers

```rust
pub fn numbers(&self) -> [f32; 8]
```

The picks and amounts in catalogue order, which shaders read as `opt(0)` and on. Colours and words are skipped. A pick gives its number from `to`, or its index. Reordering settings in the catalogue changes what a shader reads.
