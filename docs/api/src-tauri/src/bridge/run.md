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

## MOST

```rust
const MOST: usize = 8;
```

The most things one run brings to the shelf.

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

## wait

```rust
fn wait(mut c: Command, name: &str, until: Instant, watch: &Watch) -> Result<(), String>
```

Starts an order and waits for its end, for a stop or for the time limit.

## told

```rust
fn told(folder: &Path, name: &str) -> Result<String, String>
```

What the script said, or why it did not work, with the line.

## ending

```rust
fn ending(p: &Path) -> String
```

The ending of a file in small letters.

## inside

```rust
fn inside(dir: &Path) -> Vec<PathBuf>
```

What lies in a folder, in order.

## film

```rust
fn film(dir: &Path) -> Result<Option<PathBuf>, String>
```

Makes a folder of pictures into a film of 30 pictures a second that keeps what is see-through.

## bring

```rust
fn bring(out: &Path, shelf: &Path) -> Result<Vec<String>, String>
```

Puts everything that came out on the shelf. Other files than pictures, films and models are left behind.

## run

```rust
pub fn run(b: &dyn Bridge, script: &str, shelf: &Path, watch: &Watch) -> Result<Made, String>
```

All of it, for a script the person agreed to.
