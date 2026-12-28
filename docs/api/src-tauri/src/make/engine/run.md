# src-tauri/src/make/engine/run.rs

Runs an engine's program: without a window, below other programs, on the right graphics card, tied to TCursor, with every line it says handed on.

## LOOK_UP

```rust
const LOOK_UP: Duration
```

How often it looks whether it must end.

## LONGEST

```rust
const LONGEST: Duration
```

The longest run, one hour.

## LAST_LINES

```rust
const LAST_LINES: usize
```

How many of its last lines are kept to explain a failure.

## NO_MEMORY

```rust
pub const NO_MEMORY: &str
```

The error when the graphics card is too small or too full. A lost card counts too: that is what a full one looks like to a program.

## lines

```rust
fn lines(from: impl Read + Send + 'static, to: Sender<String>)
```

Reads an output on a thread. A line that is written over again counts as a new line, as progress bars do.

## quiet

```rust
fn quiet(c: &mut Command)
```

No window, no input, and less important than other programs.

## Running

```rust
struct Running
```

The program. It and all it started end when this is dropped.

## why

```rust
fn why(status: ExitStatus, last: &[String]) -> String
```

Why it failed, in plain words: too little memory, a missing part of Windows, a processor that is too old, or what it said itself.

## run

```rust
pub fn run(mut c: Command, w: &Watch, hear: &mut dyn FnMut(&str)) -> Result<(), String>
```

Runs it to its end, or ends it when the watch says so.
