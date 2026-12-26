# src-tauri/src/process/worker.rs

A program that works beside this one (an ffmpeg that takes input on stdin or writes a file), with its last error text kept for the failure message. Dropping it before `finish` stops it.

## LAST_WORDS

```rust
const LAST_WORDS: usize = 600;
```

How much of the end of stderr is kept, in characters.

## Worker

```rust
pub struct Worker { name: &'static str, child: Child, said: Option<JoinHandle<String>> }
```

`name` heads the error message; `said` is the thread collecting stderr, so the program never blocks on a full pipe.

## Worker::start

```rust
pub fn start(name: &'static str, cmd: &mut Command) -> Result<Self>
```

Spawns `cmd` with stdout discarded and stderr piped. Fails with "start {name}".

## Worker::stdin

```rust
pub fn stdin(&mut self) -> Option<&mut ChildStdin>
```

The program's input, when the command piped it.

## Worker::stop

```rust
pub fn stop(&mut self)
```

Kills the program and waits for it.

## Worker::finish

```rust
pub fn finish(&mut self) -> Result<()>
```

Closes stdin and waits. A failed exit is "{name} stopped ({status}): {what it said}".

## Worker::drop

```rust
fn drop(&mut self)
```

Calls `stop`.
