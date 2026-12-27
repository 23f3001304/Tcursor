# src-tauri/src/platform/windows/stdio.rs

The pipes this program was started with.

## take

One of them as a file.

## own

```rust
pub fn own() -> io::Result<(File, File)>
```

Takes both pipes for a protocol. After this nothing else can reach them: a stray `println!` goes where errors go, a child process reads nothing, and no child inherits them. *Why that matters:* a child that inherits the output keeps it open, and the client then waits for an end that does not come.
