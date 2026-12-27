# src-tauri/src/edit/made/recipes/mod.rs

The effects that are there from the beginning, read from the JSON files beside this one (changes, stage, print, glass, space, type). Picking one copies it with every formula and slider, free to change.

## Group

```rust
pub struct Group { pub key: String, pub name: String }
```

A heading in the list, from `groups.json`.

## Ready

```rust
pub struct Ready { pub key: String, pub name: String, pub group: String, pub say: String, pub secs: f32, pub best: f32, pub words: Option<Words>, pub made: Made }
```

`secs` is its usual length, `best` (0 to 1, default 0.45) how far into it a still shows it best. One that works on letters brings `words` to begin with. `made.like`, `name` and `say` are set from the entry.

## AllReady

```rust
pub struct AllReady { pub groups: Vec<Group>, pub all: Vec<Ready> }
```

## ready

```rust
pub fn ready() -> &'static AllReady
```

All of them, read once. Each goes through `patched`, so it is checked like a user's own. An entry that fails is left out without a message, and a file that does not parse loses all its entries; the tests are what catch this.

## named

The ready-made effect with this key.
