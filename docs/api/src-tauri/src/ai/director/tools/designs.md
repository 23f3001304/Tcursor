# src-tauri/src/ai/director/tools/designs.rs

The tool `find_design`: looks things up in the design library (`library/mod.md`) and mixes them.

## MOST

The most entries one search gives.

## FIND_DESIGN

The tool. `words` is a question, `kind` one of form, layout, treatment and movement, `key` one entry or several with commas between them.

## run

With `key` the whole entry, or the mix of them. With `words` the six that fit best, a line each. With `kind` alone the names of all of that kind.

## name

Key and name.

## line

Key, kind, family, name, what it is for and what not.

## named

An entry by its key, or a message with the nearest key.

## whole

```rust
fn whole(keys: &str) -> Result<String, String>
```

What there is to know about the entries, and the finished op `graphic` with the drawing in one line of JSON. A movement that is a complete picture is given back like a form.

## laid

```rust
fn laid(e: &Entry) -> Vec<String>
```

A treatment or a movement alone: what it changes in a drawing and in its pictures, what lies over each picture, under all parts and above them, and how the parts come.

## told

The places of a layout, the part to carry into the next picture, and the ready-made graphic that tells the same.
