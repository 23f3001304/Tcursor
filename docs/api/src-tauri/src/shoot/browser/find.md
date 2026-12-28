# src-tauri/src/shoot/browser/find.rs

Finds a browser that can be driven.

## PLACES

```rust
const PLACES: [&str; 3] = ["ProgramFiles(x86)", "ProgramFiles", "LOCALAPPDATA"];
```

Where Windows keeps programs.

## PROGRAMS

```rust
const PROGRAMS: [&str; 2] = [ "Microsoft/Edge/Application/msedge.exe", "Google/Chrome/Application/chrome.exe", ];
```

The browsers, the one that comes with Windows first.

## NONE

```rust
const NONE: &str = "TCursor needs Microsoft Edge or Google Chrome for this, and found neither.";
```

Said when there is none.

## find

```rust
pub fn find() -> Result<PathBuf, String>
```

The browser of this computer.

## find_in

```rust
fn find_in(place: impl Fn(&str) -> Option<PathBuf>) -> Result<PathBuf, String>
```

The same with other places, for tests.
