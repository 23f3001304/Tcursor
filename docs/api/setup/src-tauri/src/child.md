# setup/src-tauri/src/child.rs

Running another installer or uninstaller to its end, and looking on while it works.

## run

```rust
pub fn run(program: &Path, args: &str, looking: impl FnMut()) -> Result<i32, Stop>
```

Gives the exit code and calls `looking` about ten times a second until then. The arguments go over exactly
as written: NSIS wants the folder after `_?=` last and without quotes, also when it has spaces.

The working folder is the temporary one, because a folder that some program works in cannot be deleted.

## tail

The end of what the program complained about, for the log.
