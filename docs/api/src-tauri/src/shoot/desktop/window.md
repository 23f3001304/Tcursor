# src-tauri/src/shoot/desktop/window.rs

An open window as a stage. The picture counts as 1280 points wide, so the hand moves as on a page.

## WIDE

```rust
const WIDE: f32 = 1280.0;
```

The width in points.

## JITTER

```rust
const JITTER: f32 = 3.0;
```

How far the pointer may be from where it was put. More was the person.

## ANSWER

```rust
const ANSWER: u32 = 40;
```

How long a program gets to show what a press did.

## YOURS

```rust
pub const YOURS: &str = "You took over, so TCursor stopped.";
```

Said when the person took over.

## OVER

```rust
const OVER: &str = "Something else lies over the window there. Move it aside and start again.";
```

Said when something covers the window.

## AWAY

```rust
const AWAY: &str = "Another window came to the front, so TCursor stopped.";
```

Said when another window has the keys.

## GONE

```rust
const GONE: &str = "The window was moved or has another size now, so TCursor stopped.";
```

Said when the window was moved.

## Window

```rust
pub struct Window { look: Box<dyn WindowPort>, hand: Box<dyn HandPort>, place: [f32; 4], put: Option<[f32; 2]>, since: u32, held: bool, ended: bool }
```

The window with its eyes and its hand.

## Window::new

```rust
pub fn new(mut look: Box<dyn WindowPort>, mut hand: Box<dyn HandPort>) -> Result<Self, String>
```

Refuses closed programs and windows that are too small, before anything moves.

## Window::sharp

```rust
fn sharp(&self) -> f32
```

Pixels for each point.

## Window::screen

```rust
fn screen(&self, at: [f32; 2]) -> [f32; 2]
```

A point as a place on the screen.

## Window::here

```rust
fn here(&self, mut t: Thing) -> Thing
```

A part with its box in points.

## Window::mine

```rust
fn mine(&mut self) -> Result<(), String>
```

An error when the pointer is not where it was put or Esc is down. Asked before everything that moves, presses or types.

## Window::keys

```rust
fn keys(&mut self) -> Result<(), String>
```

The same, and the window has to have the keys.

## Window::size

```rust
fn size(&self) -> [f32; 2]
```

The size in points.

## Window::things

```rust
fn things(&mut self) -> Result<Vec<Thing>, String>
```

All parts.

## Window::under

```rust
fn under(&mut self, at: [f32; 2]) -> Result<Option<Thing>, String>
```

The part at a point.

## Window::again

```rust
fn again(&mut self, id: u32) -> Result<Option<Thing>, String>
```

A part as it is now.

## Window::reaches

```rust
fn reaches(&mut self, id: u32, at: [f32; 2]) -> Result<bool, String>
```

Whether a press gets to a part.

## Window::focus

```rust
fn focus(&mut self) -> Result<Option<Thing>, String>
```

The part with the keys.

## Window::words

```rust
fn words(&mut self) -> Result<(String, String), String>
```

The title.

## Window::view

```rust
fn view(&mut self, part: Option<[f32; 4]>) -> Result<View, String>
```

The picture for the model.

## Window::pointer

```rust
fn pointer(&mut self) -> Option<[f32; 2]>
```

Where the real pointer is, when it is over the window. The hand begins there.

## Window::touch

```rust
fn touch(&mut self, at: [f32; 2], how: Touch) -> Result<(), String>
```

Moves or presses. Before a press the window has to be where it was, with nothing over it.

## Window::wheel

```rust
fn wheel(&mut self, at: [f32; 2], down: f32) -> Result<(), String>
```

Turns the wheel.

## Window::letter

```rust
fn letter(&mut self, c: char) -> Result<(), String>
```

Types a letter.

## Window::key

```rust
fn key(&mut self, name: &str) -> Result<(), String>
```

Presses a key.

## Window::open

```rust
fn open(&mut self, _: &str) -> Result<(), String>
```

An error, since a window has no address.

## Window::pass

```rust
fn pass(&mut self) -> Result<Pulse, String>
```

Looks for the person, then lets a sixtieth of a second pass.

## Window::drop

```rust
fn drop(&mut self)
```

Lets go of a button that is still held.
