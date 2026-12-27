# src-tauri/src/shell/brand_icon/life.rs

What the taskbar icon shows from moment to moment.

## BEAT

```rust
const BEAT: Duration
```

The time between two pictures, twelve a second. More cannot be seen at this size.

## REST

```rust
const REST: Duration = Duration::from_secs(5);
```

How soon an icon that stands still notices that the system lets things move again. News from the program itself wakes it at
once.

## Mood

```rust
pub(super) struct Mood { pub recording: bool, pub moves: bool, pub hops: u32 }
```

What the program wants. `hops` counts the exports that worked.

## Reel

```rust
pub(super) struct Reel { at: usize, hop: bool }
```

Which picture comes next.

## Reel::next

```rust
pub fn next(&mut self) -> usize
```

The opening, then the waves in a ring. A hop starts and ends with the sun at home, so when one is wanted the waves hurry on
until it is there, at most one and a half seconds.

## Life

```rust
pub(super) struct Life { mood: Mutex<Mood>, news: Condvar }
```

## Life::change

```rust
pub fn change(&self, put: impl FnOnce(&mut Mood))
```

Changes the mood and wakes the thread.

## Life::show

```rust
pub fn show(&self, system: &dyn SystemPort, window: WindowHandle, size: u32) -> Option<()>
```

- Every icon is made once and kept. *Why not freed:* the taskbar may still be reading the last one.
- It stands still while recording, when the setting is off, and when Windows is set to show no animations.
- An icon that is shown already is not sent again, so a still icon costs nothing.
