# src-tauri/src/objects/job.rs

Finding one object on this computer: where the models are, that only one search runs at a time, and never while a recording runs.

## Bench

```rust
pub struct Bench { pub models: PathBuf, pub takes: PathBuf, pub pack: &'static Pack, pub start: fn(&Path, &Ask) -> Result<Program, String> }
```

Where things are and how the program that finds objects is started. Tests have their own.

## Bench::of_user

```rust
pub fn of_user() -> Bench
```

The folders of the user: the models lie next to the settings.

## Bench::has_models

```rust
pub fn has_models(&self) -> bool
```

Whether every file of the models is there.

## Bench::eyes

```rust
fn eyes(&self, ask: Ask, w: &Watch) -> Result<Box<dyn Eyes>, String>
```

Starts the program that looks at pictures, once no demo is being filmed (`card/turn.md`). Without the models it says what they are for and how large they are.

## Bench::alone

```rust
fn alone(&self, w: &Watch) -> Result<File, String>
```

Waits until no other window and no AI client is looking for something.

## Bench::beside

```rust
fn beside(&self, w: &Watch) -> Result<Beside, String>
```

Ends the work as soon as a recording starts.

## missing

```rust
pub fn missing(paths: &ProjectPaths, all: &[Object]) -> Vec<Object>
```

The objects that have no shape yet and could have one. A box without a place, a thing nobody has pointed at, and one that nothing is for yet are left out.

## find

```rust
pub fn find(b: &Bench, paths: &ProjectPaths, o: &Object, w: &Watch) -> Result<(), String>
```

Finds the shape of an object through its whole time and keeps it. Does nothing when it is there.

## glimpse

```rust
pub fn glimpse(b: &Bench, paths: &ProjectPaths, o: &Object, corners: bool, w: &Watch) -> Result<Glimpse, String>
```

What an object looks like at the moment it was pointed at. Without the models only cards and buttons can be found.

## tidy

```rust
pub fn tidy(paths: &ProjectPaths, all: &[Object])
```

Deletes the shapes of the project that belong to none of the given objects.

## IN_USE

```rust
const IN_USE: &str = "TCursor is looking for something right now. Wait until it is done, and remove them then."
```

Said when the models cannot be removed because they are at work.

## InTurn

```rust
struct InTurn { program: Program, _turn: File }
```

The running program together with its turn on the graphics card. The program ends first, and with it the model leaves the memory.

## InTurn::look

```rust
fn look(&mut self, rgb: &[u8], first: bool) -> Result<Told, String>
```

Asks the program.

## waits

```rust
fn waits<'a>(w: &'a Watch, line: &'a str) -> impl FnMut() -> Result<(), String> + 'a
```

What is done while somebody else has the turn: it tells the user so, and ends when the work is stopped.

## Bench::beside_models

```rust
fn beside_models(&self) -> &Path
```

The folder with the lock files.

## Bench::remove_models

```rust
pub fn remove_models(&self) -> Result<(), String>
```

Deletes the folder of the models with everything that was fetched, also what is only half there. An error while they are used.
