# src-tauri/src/ports/window.rs

One open window of any program, as a port: what can be seen of it, and a real hand for it. They are two traits, so that tests bring a stand-in and never touch the real mouse.

## WindowPort

```rust
pub trait WindowPort
```

What can be seen of a window. It only reads. Places are pixels of the screen.

## WindowPort::bounds

```rust
fn bounds(&mut self) -> Result<[f32; 4], String>
```

Left, top, width and height of what the recorder films.

## WindowPort::program

```rust
fn program(&mut self) -> String
```

The file name of its program in small letters.

## WindowPort::title

```rust
fn title(&mut self) -> String
```

What stands in its title bar.

## WindowPort::parts

```rust
fn parts(&mut self) -> Result<Vec<Thing>, String>
```

Everything in it that has a name or can be used.

## WindowPort::at

```rust
fn at(&mut self, at: [f32; 2]) -> Result<Option<Thing>, String>
```

The part at a place.

## WindowPort::again

```rust
fn again(&mut self, id: u32) -> Result<Option<Thing>, String>
```

A part as it is now.

## WindowPort::holds

```rust
fn holds(&mut self, id: u32, at: [f32; 2]) -> Result<bool, String>
```

Whether the part, or something inside it, is on top at a place.

## WindowPort::focus

```rust
fn focus(&mut self) -> Result<Option<Thing>, String>
```

The part that has the keys.

## WindowPort::front

```rust
fn front(&mut self) -> bool
```

Whether the window has the keys.

## WindowPort::ours

```rust
fn ours(&mut self, at: [f32; 2]) -> bool
```

Whether a press at a place goes to this program.

## WindowPort::picture

```rust
fn picture(&mut self, part: Option<[f32; 4]>) -> Result<View, String>
```

The picture for the model, or a part of it.

## HandPort

```rust
pub trait HandPort
```

The real pointer and the real keys.

## HandPort::raise

```rust
fn raise(&mut self)
```

Brings the window to the front.

## HandPort::pointer

```rust
fn pointer(&mut self) -> [f32; 2]
```

Where the pointer is.

## HandPort::person

```rust
fn person(&mut self) -> bool
```

Whether the person holds Esc.

## HandPort::go

```rust
fn go(&mut self, to: [f32; 2]) -> Result<(), String>
```

Moves the pointer.

## HandPort::button

```rust
fn button(&mut self, down: bool) -> Result<(), String>
```

Presses the left button or lets it go.

## HandPort::wheel

```rust
fn wheel(&mut self, down: f32) -> Result<(), String>
```

Turns the wheel, in pixels of the page.

## HandPort::letter

```rust
fn letter(&mut self, c: char) -> Result<(), String>
```

Types a letter of any alphabet.

## HandPort::key

```rust
fn key(&mut self, name: &str) -> Result<(), String>
```

Presses a named key.

## HandPort::wait

```rust
fn wait(&mut self)
```

Lets a sixtieth of a second pass.
