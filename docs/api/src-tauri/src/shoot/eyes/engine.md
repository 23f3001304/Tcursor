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

## KEPT

```rust
const KEPT: u32 = 1536;
```

What stays free of the graphics card in MiB when nobody can tell how much there is.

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

Starts it on a free port and waits until it answers. The program looks by itself how much of the model fits onto the graphics card and leaves so much free as it is told; the rest is worked out on the processor.

## Running

```rust
struct Running { ask: Local, _engine: Engine, _turn: File }
```

The model together with its program and its turn on the graphics card, which ends last.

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
pub fn open(watch: &Watch) -> Result<Box<dyn Eyes>, String>
```

The best eyes on this computer that fit onto the graphics card now, or `Blind` when there are none. It waits until no object is being looked for (`card/turn.md`), says so, and ends when the work is stopped. The pack is chosen after that, by what is free then.

## beside

```rust
pub fn beside(folder: &Path) -> PathBuf
```

Where the file lies that says whose turn it is: beside the folder of the models, the same place that `objects/job.md` uses.
