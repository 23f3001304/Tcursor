# src-tauri/src/edit/art/svg/mod.rs

Takes an SVG file apart into parts, so that every piece of it can be changed and moved. Used by the `svg` key of a change and when a file is put on the shelf.

What is understood: shapes, paths, groups, `use`, text, transforms, fills, strokes, dashes, opacity, linear and radial gradients, and simple `<style>` rules. The rest is left out.

## dress

How an element is painted. See `dress.md`.

## holes

The `evenodd` rule. See `holes.md`.

## tones

Colours, lengths and transforms. See `tones.md`.

## walk

Elements to parts. See `walk.md`.

## MAX_BYTES

```rust
pub const MAX_BYTES: usize = 4 << 20;
```

The largest file, 4 MB.

## MAX_DEEP

The most elements in each other.

## MAX_NODES

The most elements.

## Drawn

```rust
pub struct Drawn { pub size: [f32; 2], pub parts: Vec<Part> }
```

The sheet and its parts.

## Node

An element with its attributes, its text and its children. Namespaces are cut off the names.

## Node::get

An attribute without the space around it.

## Node::number

An attribute as a length.

## Node::all

The element and everything inside of it.

## local

A name without its namespace.

## opened

The element of a start tag.

## tree

```rust
fn tree(text: &str) -> Result<Node, String>
```

The whole file as a tree. Wrong end tags are tolerated and open elements are closed at the end. A file beyond the limits is refused.

## read

```rust
pub fn read(text: &str) -> Result<Drawn, String>
```

The parts of an SVG, or why nothing of it can be shown. It never panics on a file cut short.
