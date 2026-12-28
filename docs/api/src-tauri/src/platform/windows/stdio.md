# src-tauri/src/platform/windows/stdio.rs

The pipes this program was started with.

## take

One of them as a file.

## nothing

```rust
fn nothing() -> io::Result<RawHandle>
```

A file that swallows everything and has nothing to read.

## C_OUTPUT

```rust
const C_OUTPUT: i32 = 1;
```

The number of the output for libraries written in C. It keeps the pipe it began with, so it is turned away on its own.

## own

```rust
pub fn own() -> io::Result<(File, File)>
```

Takes both pipes for a protocol. After this nothing else can reach them: a stray `println!` goes where errors go, what a library written in C prints goes nowhere, a child process reads nothing, and no child inherits them. *Why that matters:* a child that inherits the output keeps it open, and the client then waits for an end that does not come.
