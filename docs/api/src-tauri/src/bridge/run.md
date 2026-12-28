# src-tauri/src/bridge/run.rs

Runs a script in a program: a folder for this run, the time limit, the way back to the shelf.

## LONGEST

```rust
const LONGEST: Duration = Duration::from_secs(15 * 60);
```

The most time for one run.

## LOOK_UP

```rust
const LOOK_UP: Duration = Duration::from_millis(100);
```

How often is looked whether it ended.

## Made

```rust
pub struct Made { pub assets: Vec<String>, pub said: String }
```

The names on the shelf and what the script itself wrote.

## Said

```rust
struct Said { ok: bool, why: String, line: u32, said: String }
```

What the frame wrote down.

## quiet

```rust
pub(super) fn quiet(c: &mut Command)
```

No window, no input, and other work of the computer goes first.

## Running

```rust
struct Running { child: Child, tie: Option<Tie> }
```

A program that ends together with this.

## Running::drop

```rust
fn drop(&mut self)
```

Ends it with all it started.

## Folder

```rust
struct Folder(PathBuf);
```

The folder of one run, gone afterwards.

## Folder::new

```rust
fn new() -> Result<Self, String>
```

A fresh one with an empty `out` in it.

## Folder::drop

```rust
fn drop(&mut self)
```

Takes it away.

## far

```rust
fn far(folder: &Path) -> Option<(u32, u32)>
```

How far a render is: pictures done and pictures in all, from `now.txt`, which the kit writes.

## wait

```rust
fn wait(mut c: Command, name: &str, folder: &Path, until: Instant, watch: &Watch) -> Result<(), String>
```

Starts an order and waits for its end, for a stop or for the time limit. Meanwhile it tells how many pictures are rendered.

## told

```rust
fn told(folder: &Path, name: &str) -> Result<String, String>
```

What the script said, or why it did not work, with the line.

## lay_ready

```rust
fn lay_ready(b: &dyn Bridge, at: &Path, with: &[(String, PathBuf)]) -> std::io::Result<()>
```

Puts the kit and the asked pictures into the folder of the run, and `told.json` with the free graphics memory in MiB, or nothing when nobody knows.

## run

```rust
pub fn run(b: &dyn Bridge, script: &str, with: &[(String, PathBuf)], shelf: &Path, watch: &Watch) -> Result<Made, String>
```

All of it, for a script the person agreed to. `with` are pictures that the script finds in its folder `in`, each under its name.
