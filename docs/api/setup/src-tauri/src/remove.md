# setup/src-tauri/src/remove.rs

Uninstalling. The recordings lie in `Videos\TCursor`, and nothing here ever goes near them.

## remove

```rust
pub fn remove(found: &Found, settings_too: bool, patience: &Patience, say: Say) -> Result<(), Stop>
```

Closes TCursor, lets NSIS delete what NSIS installed, removes a copy for everyone, sweeps what is left, and
forgets the settings only when that was asked for. At the end Explorer is told that the file type is gone,
because uninstallers up to 0.2.0 do not do it.

## remove_own

Runs `uninstall.exe /S _?=<folder>`. With `_?=` NSIS works in place and stays until it is done, which gives
us its exit code, but it can then not delete itself; `sweep` does.

## sweep

What NSIS leaves: itself, our window, and files of versions it never knew. The folders `assets` and
`resources` go as a whole only when the folder around them is named after TCursor. Whatever else somebody
put there stays, and so does the folder then.

## sweep_cache

The app writes the pictures of its backgrounds to `%LOCALAPPDATA%\TCursor`, wherever it is installed itself.

## until_gone

Tries again for five seconds: Windows lets go of a file a moment after its program has ended.
