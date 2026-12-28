# src-tauri/src/shoot/page/place.rs

The page as a stage for the steps.

## FRAME_MS

```rust
const FRAME_MS: f64 = 1000.0 / 60.0;
```

How long one picture stands.

## BLINK_MS

```rust
const BLINK_MS: f64 = 530.0;
```

How long the line in a field stays lit or dark.

## thing

```rust
fn thing(v: Value) -> Result<Option<Thing>, String>
```

Reads one thing out of an answer of the page.

## Set::size

```rust
fn size(&self) -> [f32; 2]
```

The size of the page in points.

## Set::things

```rust
fn things(&mut self) -> Result<Vec<Thing>, String>
```

All things of the page.

## Set::under

```rust
fn under(&mut self, [x, y]: [f32; 2]) -> Result<Option<Thing>, String>
```

What is on top at a point.

## Set::again

```rust
fn again(&mut self, id: u32) -> Result<Option<Thing>, String>
```

A thing as it is now.

## Set::reaches

```rust
fn reaches(&mut self, id: u32, [x, y]: [f32; 2]) -> Result<bool, String>
```

Whether a press at a point reaches a thing.

## Set::focus

```rust
fn focus(&mut self) -> Result<Option<Thing>, String>
```

What has the keys.

## Set::scroller

```rust
fn scroller(&mut self, id: u32) -> Result<Option<[f32; 4]>, String>
```

The box in which a thing is scrolled, when that is not the page.

## Set::words

```rust
fn words(&mut self) -> Result<(String, String), String>
```

The title and the first words of the page.

## Set::view

```rust
fn view(&mut self, part: Option<[f32; 4]>) -> Result<View, String>
```

A picture for the model on this computer.

## Set::touch

```rust
fn touch(&mut self, at: [f32; 2], how: Touch) -> Result<(), String>
```

Moves the mouse, presses or lets go.

## Set::wheel

```rust
fn wheel(&mut self, at: [f32; 2], down: f32) -> Result<(), String>
```

Turns the wheel.

## Set::letter

```rust
fn letter(&mut self, c: char) -> Result<(), String>
```

Types a letter.

## Set::key

```rust
fn key(&mut self, name: &str) -> Result<(), String>
```

Presses a key by its name.

## Set::open

```rust
fn open(&mut self, address: &str) -> Result<(), String>
```

Opens an address and waits for the page.

## Set::pass

```rust
fn pass(&mut self) -> Result<Pulse, String>
```

A sixtieth of a second: the page moves on, and the film gets a picture.

## Set::turned_away

```rust
fn turned_away(&mut self) -> Option<String>
```

Where the page wanted to go and was not let.
