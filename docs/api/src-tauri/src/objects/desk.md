# src-tauri/src/objects/desk.rs

Finds the objects of the open project one after the other while the user goes on working.

## State

```rust
pub struct State { pub folder: PathBuf, pub found: Vec<String>, pub now: Option<Busy>, pub trouble: Vec<(String, String)> }
```

How far the objects are: which shapes are there, what is being looked for, and what was not found and why.

## Busy

```rust
pub struct Busy { pub id: String, pub now: Now }
```

The object that is being looked for, with the line and the part of it that is done.

## Desk

```rust
pub struct Desk(Mutex<Inner>)
```

The state behind a lock. One thread works at most.

## Desk::want

```rust
pub fn want(self: &Arc<Self>, b: Bench, folder: PathBuf, objects: Vec<Object>, again: Option<String>, tell: Tell) -> State
```

Takes the objects as they are now. What nobody wants any more is stopped, what is missing is looked for, and what was given up is only tried again when it is `again`.

## Desk::state

```rust
pub fn state(&self) -> State
```

The state right now.

## Desk::busy

```rust
pub fn busy(&self) -> bool
```

Whether the thread still works. It is true from the moment `want` has started it.

## Desk::stop

```rust
pub fn stop(&self)
```

Ends the search that runs. The object counts as given up and is not started again by itself.

## Desk::work

```rust
fn work(self: Arc<Self>, b: Bench, tell: Tell)
```

Takes one missing object after the other until none is left. One that was changed meanwhile is not given up but looked for again.

## Desk::say

```rust
fn say(&self, now: Now, tell: &Tell)
```

Passes on how far the search is, once for every whole percent.
