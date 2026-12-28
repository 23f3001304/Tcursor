# src-tauri/src/export/looks/shaders.rs

The WGSL files of the looks, built into the program, and how one section is cut out of them.

## sections

```rust
fn sections(files: &[&'static str]) -> Sections
```

One file holds many looks, each under a line `//# name`. This maps each name to its text.

## fx_source

```rust
pub fn fx_source(name: &str, own: Option<&Own>) -> Option<String>
```

The full source of a picture effect: the shared parts, `parts.wgsl` for looks that share a pass, and its section. The section `text` gets the air code of the text's `own`, or the plain one. For `made`, `own.fx` is the whole code, or a pass that leaves the picture as it is.

## mesh_source

```rust
pub fn mesh_source(name: &str, own: Option<&Own>) -> Option<String>
```

The same for a shape in space. For `made` and `made glass` the code comes from `own.fx`, or draws nothing but the picture.

## OWN_FX

```rust
const OWN_FX: &str = "text";
```

The pass whose text may bring formulas.

## FX_NONE

```rust
const FX_NONE: &str = ..;
```

A written pixel effect before its code is there.

## MESH_NONE

```rust
const MESH_NONE: &str = ..;
```

The same for sheets.

## ink_source

```rust
pub fn ink_source(own: Option<&Own>) -> String
```

The letter shader with the text's texture code, or the plain one.

## dabs_source

```rust
pub fn dabs_source(name: &str) -> Option<String>
```

The same for sprites.

## reads_window

```rust
pub fn reads_window(name: &str) -> bool
```

Whether an effect samples the window itself. It searches the section's text for the names of the sampling functions, and the plan uses it to decide whether the window picture is made.

## COMMON

```rust
pub const COMMON: &str = include_str!("shaders/common.wgsl");
```

The shader file `common.wgsl`, built into the program.

## SCENE

```rust
pub const SCENE: &str = include_str!("shaders/scene.wgsl");
```

The shader file `scene.wgsl`, built into the program.

## ONTO

```rust
pub const ONTO: &str = include_str!("shaders/onto.wgsl");
```

The shader file `onto.wgsl`, built into the program.

## SEA

```rust
pub const SEA: &str = include_str!("shaders/sea.wgsl");
```

The shader file `sea.wgsl`, built into the program.

## COPY

```rust
pub const COPY: &str = include_str!("shaders/copy.wgsl");
```

The shader file `copy.wgsl`, built into the program. `fs` copies, `fs_last` copies into 8 bits with a fine noise, and `fs_half` makes a picture half its size.

## DOWN

```rust
pub const DOWN: &str = include_str!("shaders/down.wgsl");
```

The shader file `down.wgsl`, built into the program.

## ONLY

```rust
pub const ONLY: &str = include_str!("shaders/only.wgsl")
```

The passes for objects: a shape on the window, the mix inside and outside of it, a hole that closes, and a shadow.
