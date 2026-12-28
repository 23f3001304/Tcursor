# src-tauri/src/platform/windows/desk/input.rs

The real pointer and keys, through `SendInput`. No test makes one.

## FRAME

```rust
const FRAME: Duration = Duration::from_nanos(16_666_667);
```

A sixtieth of a second.

## NOTCH

```rust
const NOTCH: f32 = 100.0;
```

How far programs move for one notch of the wheel.

## Hand

```rust
pub struct Hand { window: HWND, next: Instant }
```

The hand for one window.

## Hand::new

```rust
pub fn new(window: HWND) -> Self
```

Begins to count the time from now.

## send

```rust
fn send(all: &[INPUT]) -> Result<(), String>
```

Hands input to Windows, with a plain message when it does not take it.

## mouse

```rust
fn mouse(flags: MOUSE_EVENT_FLAGS, data: i32) -> INPUT
```

A mouse input.

## key

```rust
fn key(vk: VIRTUAL_KEY, unit: u16, flags: KEYBD_EVENT_FLAGS) -> INPUT
```

A key input. Letters go in as their number in Unicode, so the keyboard layout does not matter.

## named

```rust
fn named(name: &str) -> Option<VIRTUAL_KEY>
```

The key of a name in a step.

## Hand::raise

```rust
fn raise(&mut self)
```

Brings the window to the front.

## Hand::pointer

```rust
fn pointer(&mut self) -> [f32; 2]
```

Asks Windows where the pointer is.

## Hand::person

```rust
fn person(&mut self) -> bool
```

Looks whether Esc is down.

## Hand::go

```rust
fn go(&mut self, [x, y]: [f32; 2]) -> Result<(), String>
```

Sets the pointer, and tells the programs that a mouse has moved.

## Hand::button

```rust
fn button(&mut self, down: bool) -> Result<(), String>
```

The left button.

## Hand::wheel

```rust
fn wheel(&mut self, down: f32) -> Result<(), String>
```

The wheel.

## Hand::letter

```rust
fn letter(&mut self, c: char) -> Result<(), String>
```

A letter, down and up.

## Hand::key

```rust
fn key(&mut self, name: &str) -> Result<(), String>
```

A key, down and up.

## Hand::wait

```rust
fn wait(&mut self)
```

Sleeps to the next sixtieth. Time lost by a long look is not made up by hurrying.
