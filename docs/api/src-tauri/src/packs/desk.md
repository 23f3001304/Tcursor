# src-tauri/src/packs/desk.rs

Where models are asked for. They come one after the other, on a thread of their own, and go on when the page that asked is closed.

## IN_USE

```rust
const IN_USE: &str
```

Said when models cannot go because they are at work.

## WAIT

```rust
const WAIT: &str
```

Said when something has to wait for a download.

## TWICE

```rust
const TWICE: &str
```

Said when another program of TCursor downloads.

## FOLDER

```rust
pub const FOLDER: &str = "folder";
```

The key under which moving is told and stopped.

## Inside

```rust
struct Inside
```

Who waits, what comes now, whether something moves, and what went wrong.

## Tell

```rust
type Tell = Box<dyn Fn(Now) + Send + Sync>;
```

Who hears about it.

## Desk

```rust
pub struct Desk
```

The place, the list, who hears about it, and what is inside.

## same

```rust
fn same(a: &Pack, b: &Pack) -> bool
```

Whether two are the same one.

## resting

```rust
fn resting(own: &Path) -> Result<[File; 2], String>
```

Nobody uses a model for as long as the answer lives: not the programs that see, not those that make (`card/turn.md`), and nobody writes captions.

## Desk::new

```rust
pub fn new(place: Place, all: &'static [&'static Pack], tell: Tell) -> Arc<Self>
```

A desk.

## Desk::held

```rust
fn held(&self) -> MutexGuard<'_, Inside>
```

What is inside.

## Desk::named

```rust
fn named(&self, key: &str) -> Result<&'static Pack, String>
```

One of them by its key.

## Desk::shared

```rust
fn shared(&self, pack: &Pack, f: &File) -> bool
```

Whether another one brings the same file.

## Desk::begun

```rust
fn begun(&self, folder: &Path, pack: &Pack) -> bool
```

Whether some of it is there that belongs to it alone. A program that several models need says nothing about any one of them.

## Desk::line

```rust
fn line(&self, i: &Inside, folder: &Path, pack: &'static Pack) -> Line
```

How one of them is.

## Desk::all

```rust
pub fn all(&self) -> All
```

How everything is.

## Desk::say

```rust
fn say(&self)
```

Tells it.

## Desk::fetch

```rust
pub fn fetch(self: &Arc<Self>, key: &str) -> Result<(), String>
```

Puts it, and what it needs, at the end of those that wait. One that is there or waits already is left as it is.

## Desk::work

```rust
fn work(&self)
```

Works off what waits. When one fails, those that need it do not come either.

## Desk::next

```rust
fn next(&self) -> Option<(&'static Pack, Arc<AtomicBool>)>
```

The next one, or the end of the work. Both are decided in one step, so that nothing asked for in between is forgotten.

## Desk::get

```rust
fn get(&self, pack: &'static Pack, stop: &AtomicBool) -> Result<(), String>
```

Fetches one, while no other program of TCursor does.

## Desk::stop

```rust
pub fn stop(&self, key: &str)
```

Ends the downloading of one, or its waiting, or the moving. What is there stays.

## Desk::at_rest

```rust
fn at_rest(&self, i: &Inside) -> Result<(), String>
```

An error while something is downloaded or moved.

## Desk::remove

```rust
pub fn remove(&self, key: &str) -> Result<(), String>
```

Takes one away. A file that another one still needs stays.

## Desk::shift

```rust
pub fn shift(self: &Arc<Self>, picked: &Path) -> Result<(), String>
```

Moves everything to a folder the person picked, on a thread of its own.
