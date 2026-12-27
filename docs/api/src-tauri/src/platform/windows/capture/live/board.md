# src-tauri/src/platform/windows/capture/live/board.rs

Between the capture, which must not wait, and the thread that shows the pictures.

## BEAT

```rust
pub(super) const BEAT: Duration = Duration::from_millis(33);
```

The shortest time between two pictures, about thirty a second.

## Over

```rust
pub(super) enum Over { Stopped, Gone }
```

Why there are no more pictures: nobody looks any more, or the target is gone. Only the second one is told to the page.

## Easel

```rust
pub(super) trait Easel: Send { fn read(&mut self) -> Option<TargetPicture>; }
```

Where a picture comes from once it is asked for. `Shrink` in the app, a number in the tests.

## State

```rust
struct State<E> { easel: Option<E>, fresh: bool, over: Option<Over> }
```

`fresh` - there is something that was not shown yet.

## Board

```rust
pub(super) struct Board<E = Shrink> { state: Mutex<State<E>>, news: Condvar }
```

The capture leaves its newest frame here and goes on. The thread that shows it takes what is newest at that moment, so
frames are skipped while it is busy, but never the last one: the picture that stays is always the one that is true.

## Board::change

```rust
pub fn change(&self, put: impl FnOnce(&mut Option<E>))
```

Puts something new on the easel.

## Board::end

```rust
pub fn end(&self, how: Over)
```

The first reason stays.

## Board::show

```rust
pub fn show(&self, to: Changes)
```

Runs until the end, on a thread of its own. A target that is gone still has its last picture shown first. The waiting after a
picture ends at once when it is over.
