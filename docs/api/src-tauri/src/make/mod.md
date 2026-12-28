# src-tauri/src/make/mod.rs

Pictures and 3D models that TCursor makes itself. A request is plain data; `job.rs` works on it, `split.rs` takes a photograph apart, `engine` paints, `clean` makes it usable, `mark` notes that a model made it, and `shelf/add/made.rs` puts it on the shelf. See `setup.rs` for what the user picked and `fetch` for what has to be on the computer.

## What

```rust
pub enum What
```

A picture, or a 3D model.

## Kind

```rust
pub enum Kind
```

What kind of picture. It decides the size, the added words and the cleaning.

## Kind::alone

```rust
pub fn alone(self) -> bool
```

Whether it is one thing that is cut out.

## Ask

```rust
pub struct Ask
```

A request, from the window, from an AI tool, or kept with an asset. As JSON: `{"what": "picture", "say": "a red mug", "kind": "object", "like": ["mug-1a2b3c4d"], "size": [1024, 1024], "seed": 7}`. Only `say` is needed.

## Made

```rust
pub struct Made
```

How an asset came to be: the request, with the seed that was used if the engine has one, and the name of the engine.

## MOST_WORDS

```rust
pub const MOST_WORDS: usize
```

The most letters of a request, 600.

## MOST_LIKE

```rust
pub const MOST_LIKE: usize
```

The most assets it can look like, 3.

## LEAST_SIDE

```rust
const LEAST_SIDE: u32
```

The shortest side in pixels.

## MOST_SIDE

```rust
const MOST_SIDE: u32
```

The longest side in pixels.

## MOST_PIXELS

```rust
const MOST_PIXELS: u32
```

The most pixels, a little more than Full HD.

## STEP

```rust
const STEP: u32
```

Sides are multiples of this.

## usual

```rust
fn usual(ask: &Ask) -> [u32; 2]
```

The size of a kind when none is given: 1024 x 1024 for objects, textures and models, 832 x 1216 for characters, 1536 x 864 for scenes and photos.

## fitted

```rust
fn fitted(size: [u32; 2]) -> [u32; 2]
```

The nearest size the models can paint, in the same shape.

## Ask::checked

```rust
pub fn checked(mut self) -> Result<Self, String>
```

The request with clean words and a real size, or why it is turned down: no words, too many, too many assets, or something that is not made.

## Ask::name

```rust
pub fn name(&self) -> String
```

The first few words with a capital, as the asset's name.
