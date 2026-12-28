# src-tauri/src/ai/director/tools/making.rs

The tools `make_picture`, `make_model` and `split_picture`. They wait until the asset is there and answer with its id and a look at it. When making is not set up they say so in words and do nothing.

## MOST

```rust
const MOST: usize
```

The most in one run.

## MOST_WORDS

```rust
const MOST_WORDS: usize
```

The most letters.

## SEED

```rust
const SEED: Kind
```

A seed that every engine takes.

## SEED_SAY

```rust
const SEED_SAY: &str
```

What a seed is for.

## MAKE_PICTURE

```rust
pub const MAKE_PICTURE: Tool
```

As in `{"say": "a red mug, matte", "kind": "object"}`. With `like` it takes on a look, with `shape` it is wide, square or tall.

## MAKE_MODEL

```rust
pub const MAKE_MODEL: Tool
```

As in `{"say": "a wooden toy car", "like": ["a-wooden-toy-car-5e6f7a8b"]}`.

## SPLIT_PICTURE

```rust
pub const SPLIT_PICTURE: Tool
```

As in `{"id": "a-hiker-1a2b3c4d", "front": "the hiker"}`. It answers with the two new assets and a look at both.

## Making

```rust
pub struct Making {
    pub bench: Option<Bench>,
    pub watch: Watch,
    pub count: usize,
    pub said: usize,
}
```

What a run needs for it: the folders, somebody who hears the progress, how many were made, and how many paragraphs were said.

## size

```rust
fn size(shape: Option<String>) -> [u32; 2]
```

The size of a shape.

## bench

```rust
fn bench(making: &Making, what: What) -> Result<Bench, String>
```

The folders for a run, or in words why nothing can be made now: it is not set up, or the run has made its most.

## shown

```rust
fn shown(all: &[&Asset]) -> Vec<Vec<u8>>
```

A look at each of them.

## apart

```rust
fn apart(w: &mut Workspace, a: &Args) -> Result<Reply, String>
```

Takes a photo apart. It counts as one made picture.

## made

```rust
fn made(w: &mut Workspace, a: &Args, what: What) -> Result<Reply, String>
```

Both tools.
