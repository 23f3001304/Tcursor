# src-tauri/src/shoot/run/stage.rs

What a place has to offer so that steps can be played there.

## Touch

```rust
pub enum Touch { Move, Down, Up }
```

What the mouse does.

## View

```rust
pub struct View { pub jpeg: Vec<u8>, pub w: u32, pub h: u32 }
```

A picture for the model. It never leaves this computer.

## Pulse

```rust
pub struct Pulse { pub moved: bool, pub busy: bool }
```

What happened in a sixtieth of a second.

## Stage

```rust
pub trait Stage
```

A page, a window or a stand-in for tests.

## Stage::size

```rust
fn size(&self) -> [f32; 2]
```

Its size in points.

## Stage::things

```rust
fn things(&mut self) -> Result<Vec<Thing>, String>
```

All things that are there.

## Stage::under

```rust
fn under(&mut self, at: [f32; 2]) -> Result<Option<Thing>, String>
```

What is on top at a point.

## Stage::pointer

```rust
fn pointer(&mut self) -> Option<[f32; 2]>
```

Where the pointer is before the first step, when it is a real one.

## Stage::again

```rust
fn again(&mut self, id: u32) -> Result<Option<Thing>, String>
```

A thing as it is now.

## Stage::reaches

```rust
fn reaches(&mut self, id: u32, at: [f32; 2]) -> Result<bool, String>
```

Whether a press at a point reaches the thing.

## Stage::focus

```rust
fn focus(&mut self) -> Result<Option<Thing>, String>
```

What has the keys.

## Stage::scroller

```rust
fn scroller(&mut self, _id: u32) -> Result<Option<[f32; 4]>, String>
```

The box a thing is scrolled in.

## Stage::words

```rust
fn words(&mut self) -> Result<(String, String), String>
```

The title and the first words.

## Stage::view

```rust
fn view(&mut self, part: Option<[f32; 4]>) -> Result<View, String>
```

The picture, or a part of it.

## Stage::touch

```rust
fn touch(&mut self, at: [f32; 2], how: Touch) -> Result<(), String>
```

Moves the mouse, presses or lets go.

## Stage::wheel

```rust
fn wheel(&mut self, at: [f32; 2], down: f32) -> Result<(), String>
```

Turns the wheel.

## Stage::letter

```rust
fn letter(&mut self, c: char) -> Result<(), String>
```

Types a letter.

## Stage::key

```rust
fn key(&mut self, name: &str) -> Result<(), String>
```

Presses a key by its name.

## Stage::open

```rust
fn open(&mut self, address: &str) -> Result<(), String>
```

Opens an address.

## Stage::pass

```rust
fn pass(&mut self) -> Result<Pulse, String>
```

Lets a sixtieth of a second pass.

## Stage::turned_away

```rust
fn turned_away(&mut self) -> Option<String>
```

Where it wanted to go and was held back.
