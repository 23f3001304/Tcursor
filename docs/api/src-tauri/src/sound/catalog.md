# src-tauri/src/sound/catalog.rs

Reads `catalog.json`: the effects in their groups and the styles of music, with their names, one sentence for each, their usual, shortest and longest length, and where in a sound its strongest moment lies. The editor reads the same file.

## Entry

```rust
pub struct Entry {
    pub key: String,
    pub name: String,
    pub group: String,
    pub say: String,
    pub secs: f32,
    pub least: f32,
    pub most: f32,
    pub hit: f32,
    pub fills: bool,
    pub wave: String,
}
```

One effect. `hit` is the place of the strongest moment, from 0 to 1. `fills` means that it lasts as long as its block, like typing or a hum. `wave` is the picture on its card in the editor: how high it stands in each of 32 stretches, from 0 to 9. A test compares it with the sound itself and prints the right one.

## Named

```rust
pub struct Named {
    pub key: String,
    pub name: String,
}
```

A group and its name.

## StyleEntry

```rust
pub struct StyleEntry {
    pub key: String,
    pub name: String,
    pub say: String,
    pub bpm: u32,
    pub wave: String,
}
```

One style of music and its usual pace in beats a minute.

## Catalog

```rust
pub struct Catalog {
    pub groups: Vec<Named>,
    pub effects: Vec<Entry>,
    pub styles: Vec<StyleEntry>,
}
```

The whole list.

## catalog

```rust
pub fn catalog() -> &'static Catalog
```

The list, read once.

## effect

```rust
pub fn effect(key: &str) -> Option<&'static Entry>
```

The effect with this key.

## style

```rust
pub fn style(key: &str) -> Option<&'static StyleEntry>
```

The style with this key.
