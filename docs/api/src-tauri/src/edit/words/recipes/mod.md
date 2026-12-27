# src-tauri/src/edit/words/recipes/mod.rs

The ready-made styles, textures, motions and whole texts of the free text, read from the JSON files beside this one.

## Recipe

```rust
pub struct Recipe { pub key: String, pub name: String, pub group: String, pub say: String, pub secs: f32, pub words: Value }
```

`words` is a change to lay over a text. `say` describes it to the user and the AI; motions and texts also have a `group` and a length in `secs`.

## Group

```rust
pub struct Group { pub key: String, pub name: String }
```

## Recipes

```rust
pub struct Recipes { pub groups: Vec<Group>, pub styles: Vec<Recipe>, pub textures: Vec<Recipe>, pub motions: Vec<Recipe>, pub texts: Vec<Recipe> }
```

`styles` say how letters look, `textures` (a part of `ink`) what they are made of, `motions` how they move, and `texts` are whole texts made of one of each.

## recipes

```rust
pub fn recipes() -> &'static Recipes
```

All of them, read once. Panics if a bundled file is broken.

## named

The recipe with this key in one of the lists.
