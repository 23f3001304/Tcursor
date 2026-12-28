# src-tauri/src/shoot/browser/mod.rs

A browser of TCursor's own: started unseen with an empty profile in a folder that is gone afterwards, and driven through its debugging port on this computer. The person's own browser is never touched.

## START

```rust
const START: Duration = Duration::from_secs(30);
```

How long the browser may take to start.

## NOT_UP

```rust
const NOT_UP: &str = "The browser did not start.";
```

Said when it does not.

## Browser

```rust
pub struct Browser { pub talk: Talk, _run: Running }
```

The running browser and the line to its page.

## Running

```rust
struct Running { child: Child, tie: Option<Tie>, home: PathBuf }
```

The program, its tie to TCursor and its folder. Takes all of it away when it is dropped.

## own_folder

```rust
fn own_folder() -> PathBuf
```

A new name for a profile folder.

## command

```rust
fn command(program: &Path, home: &Path, seen: bool) -> Command
```

How the browser is started. `seen` leaves out the option that hides it.

## port

```rust
fn port(home: &Path) -> Option<u16>
```

The port the browser chose, from the file it writes.

## page

```rust
fn page(port: u16) -> Option<String>
```

The path of the line to its first page.

## Browser::start

```rust
pub fn start(seen: bool) -> Result<Self, String>
```

Starts it and waits until its page can be talked to.

## Browser::drop

```rust
fn drop(&mut self)
```

Asks the browser to close.

## Running::drop

```rust
fn drop(&mut self)
```

Ends the program and removes its folder.
