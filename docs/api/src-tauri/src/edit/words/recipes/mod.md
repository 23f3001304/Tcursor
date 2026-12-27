# src-tauri/src/edit/words/recipes/mod.rs

The ready-made styles, textures, motions and whole texts of the free text, read from the JSON files beside this one. Whole texts lie in `texts.json` and in `texts/` (`interface.json`: bubbles, a prompt, keys and other things of a screen; `moving.json`: layouts, movements and letters that react to the pointer).

## Recipe

```rust
pub struct Recipe { pub key: String, pub name: String, pub group: String, pub say: String, pub secs: f32, pub best: Option<f32>, pub words: Value }
```

`words` is a change to lay over a text. `say` describes it to the user and the AI; motions and texts also have a `group` and a length in `secs`. `best` (0 to 1) is how far into a text a still shows it best; without it that is the middle.

## Group

```rust
pub struct Group { pub key: String, pub name: String }
```

A heading. The first ones are those of the movements (`motions.json`), then come those of `groups.json`, which whole texts and the written effects on words (`edit/made/recipes`) share.

## Recipes

```rust
pub struct Recipes { pub groups: Vec<Group>, pub styles: Vec<Recipe>, pub textures: Vec<Recipe>, pub motions: Vec<Recipe>, pub texts: Vec<Recipe> }
```

`styles` say how letters look, `textures` (a part of `ink`) what they are made of, `motions` how they move, and `texts` are whole texts, made of one of each or with a look and a movement of their own.

## TEXTS

```rust
const TEXTS: [&str; 2]
```

The files with more whole texts.

## join

```rust
fn join(all: &mut Value, more: Value)
```

Adds the entries of one list to another.

## recipes

```rust
pub fn recipes() -> &'static Recipes
```

All of them, read once. Panics if a bundled file is broken.

## named

The recipe with this key in one of the lists.
