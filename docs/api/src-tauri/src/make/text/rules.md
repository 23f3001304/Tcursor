# src-tauri/src/make/text/rules.rs

Adds a few plain words to the request, by kind. Their own words always stay as they are.

## lead

```rust
fn lead(ask: &Ask) -> &'static str
```

What goes before: how the reference pictures are meant, or that it is a photograph.

## tail

```rust
fn tail(kind: Kind) -> &'static str
```

What goes after: one thing with room around it, a whole picture, a surface that repeats.

## PLAIN

```rust
const PLAIN: &str
```

Asks for the ground that `clean::cut` can take away.

## CLEAR

```rust
const CLEAR: &str
```

For an engine that leaves the ground out by itself. It says nothing of a ground, because that would paint one.

## ROUND

```rust
const ROUND: &str
```

The view that a 3D model needs.

## whole

```rust
pub fn whole(ask: &Ask, clear: bool) -> String
```

All of it together.
