# src-tauri/src/ai/director/eyes/shapes.rs

The shapes of a draft's objects, found while the AI goes on with its work.

## Shapes

```rust
pub struct Shapes { desk: Arc<Desk>, last: State }
```

A desk (`objects/desk.md`) of its own. It stops when the run ends.

## Shapes::want

```rust
pub fn want(&mut self, b: Bench, paths: &ProjectPaths, all: &[Object])
```

Begins to look for what is missing.

## Shapes::wait

```rust
pub fn wait(&mut self)
```

Waits until all of it is found, but no longer than 40 seconds, because a client on a pipe gives up after a minute.

## Shapes::missed

```rust
pub fn missed(&self) -> Vec<String>
```

What the picture cannot show yet, in whole sentences.
