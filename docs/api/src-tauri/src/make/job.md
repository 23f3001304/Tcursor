# src-tauri/src/make/job.rs

One job from the request to the asset on the shelf: check the words, pick the engine, make sure that nothing else is being made and no take runs, paint, clean, mark, keep. A 3D model starts from a picture: the one it is given, or one that is painted first.

## ONE

```rust
const ONE: &str
```

The error of a second job.

## BROKEN

```rust
const BROKEN: &str
```

The error when what came back is no picture.

## LIKE_SIDE

```rust
const LIKE_SIDE: usize
```

The longer side of a reference picture.

## GROUND

```rust
const GROUND: u8
```

The grey under a reference that was cut out.

## LARGE

```rust
const LARGE: usize
```

The longer side of a kept picture, at most.

## SMALL

```rust
const SMALL: usize
```

The longer side of the small copy.

## PICTURE_PART

```rust
const PICTURE_PART: f32
```

How much of the way to a model the picture takes.

## alone

```rust
pub(super) fn alone(b: &Bench) -> Result<File, String>
```

Takes the lock file (`card/turn.md`), or says that something is being made.

## busy

```rust
pub fn busy(b: &Bench) -> bool
```

Whether something is being made, also by another TCursor.

## Room

```rust
pub struct Room(PathBuf);
```

A folder for the files in between, removed with everything in it when it is dropped.

## Room::new

```rust
pub fn new() -> Result<Self, String>
```

A new empty one in the temp folder.

## Room::path

```rust
pub fn path(&self) -> &Path
```

Where it lies.

## straight

```rust
fn straight(of: &Image) -> Pixels
```

A picture of the shelf with the opacity taken out of the colours.

## seen

```rust
fn seen(id: &str) -> Result<Pixels, String>
```

An asset as a picture, whatever kind it is.

## likes

```rust
fn likes(ask: &Ask) -> Result<Vec<Vec<u8>>, String>
```

The reference pictures as PNG on a plain ground. For a character it is the first picture ever made of it.

## Job

```rust
struct Job<'a>
```

What all steps share.

## Job::cut

```rust
fn cut(&self, p: &Pixels, w: &Watch) -> Result<Option<Pixels>, String>
```

The thing without its ground: by its own opacity, by BiRefNet when that is there, or by `clean::cut`. `None` when none of them finds it.

## Job::paint

```rust
fn paint(&self, e: &dyn Engine, ask: &Ask, w: &Watch) -> Result<[Pixels; 2], String>
```

The picture as it came and as it is after cleaning. One that cannot be cut out stays whole.

## Job::picture

```rust
fn picture(&self, e: &dyn Engine, ask: Ask) -> Result<Asset, String>
```

A picture on the shelf. A character also gets its first picture, uncut.

## Job::model

```rust
fn model(&self, e: &dyn Engine, painter: Option<Box<dyn Engine>>, ask: Ask) -> Result<Asset, String>
```

A 3D model on the shelf, with the picture it was made from.

## Job::kept

```rust
fn kept(&self, mut ask: Ask, by: String, seeded: bool, picture: &Pixels, glb: Option<Vec<u8>>, first: Option<Vec<u8>>) -> Result<Asset, String>
```

Hands it to the shelf with how it was made.

## any_seed

```rust
fn any_seed() -> u32
```

A number from the clock.

## make

```rust
pub fn make(b: &Bench, secrets: &dyn SecretPort, ask: Ask, w: &Watch) -> Result<Asset, String>
```

The whole job. It blocks for seconds to minutes.

## ready

```rust
pub fn ready(b: &Bench, secrets: &dyn SecretPort, what: What) -> Result<(), String>
```

Whether something can be made as it is set up now, and if not, why.
