# src-tauri/src/shoot/eyes/engine.rs

Starts the program with the model, and ends it again.

## START

```rust
const START: Duration = Duration::from_secs(120);
```

How long loading the model may take.

## NOT_UP

```rust
const NOT_UP: &str = "The eyes of TCursor did not start.";
```

Said when it does not start.

## PIECES

```rust
const PIECES: &str = "4096";
```

How many pieces a picture is cut into at most.

## MEMORY

```rust
const MEMORY: &str = "16384";
```

How much the model can keep in mind, in pieces.

## Engine

```rust
struct Engine { child: Child, tie: Option<Tie>, port: u16 }
```

The running program. Ended when it is dropped.

## Engine::drop

```rust
fn drop(&mut self)
```

Ends the program.

## program

```rust
fn program(folder: &Path) -> Option<PathBuf>
```

The program in the folder it was unpacked into.

## start

```rust
fn start(folder: &Path, pack: &pack::Pack) -> Result<Engine, String>
```

Starts it on a free port and waits until it answers.

## Running

```rust
struct Running { ask: Local, _engine: Engine }
```

The model together with its program.

## Running::find

```rust
fn find(&mut self, view: &super::View, what: &str) -> Result<Option<[f32; 2]>, String>
```

Asks the model where something is.

## Running::next

```rust
fn next(&mut self, view: &super::View, ask: &super::Ask) -> Result<super::Next, String>
```

Asks the model what to do now.

## open

```rust
pub fn open() -> Box<dyn Eyes>
```

The best eyes on this computer, or `Blind` when there are none.
