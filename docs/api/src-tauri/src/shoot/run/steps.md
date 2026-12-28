# src-tauri/src/shoot/run/steps.rs

What each step does.

## PER_SEC

```rust
const PER_SEC: f32 = 60.0;
```

Pictures in a second.

## PRESS

```rust
const PRESS: f32 = 0.09;
```

How long the button is held, in seconds.

## APPEAR

```rust
const APPEAR: f32 = 20.0;
```

How long something may take to appear.

## AFTER_CLICK

```rust
const AFTER_CLICK: f32 = 2.5;
```

How long the page may move after a click before it goes on.

## READ

```rust
const READ: f32 = 0.6;
```

The rest after a step.

## Done

```rust
type Done = (Option<[f32; 4]>, Option<u32>);
```

Where a step was, and when it clicked.

## Player::rehearsing

```rust
fn rehearsing(&self) -> bool
```

Whether this is the rehearsal.

## Player::step

```rust
pub(super) fn step(&mut self, nth: usize, s: &Step) -> Result<Done, String>
```

Plays one step and looks whether it worked.

## Player::twice

```rust
fn twice(&mut self, nth: usize, s: &Step, act: fn(&mut Self, usize, &Step, bool) -> Result<Option<Done>, String>) -> Result<Done, String>
```

Tries another way once in the rehearsal, then says what did not work.

## Player::go

```rust
fn go(&mut self, f: &Found, seed: &str) -> Result<[f32; 2], String>
```

Moves onto a thing.

## Player::press

```rust
fn press(&mut self) -> Result<u32, String>
```

Presses what lies under the pointer, after the rules have looked at it once more.

## Player::stayed

```rust
fn stayed(&mut self) -> Result<(), String>
```

An error when the page led away or asks for a human.

## Player::click

```rust
fn click(&mut self, nth: usize, s: &Step, other: bool) -> Result<Option<Done>, String>
```

A click: find, check, bring, move, rest, press, and look whether anything changed.

## Player::write

```rust
fn write(&mut self, nth: usize, s: &Step, other: bool) -> Result<Option<Done>, String>
```

Typing: into the field that really has the keys, letter by letter, and a look whether the words stand there.

## Player::drag

```rust
fn drag(&mut self, nth: usize, s: &Step) -> Result<Done, String>
```

Takes hold of a thing and pulls it.

## Player::there

```rust
fn there(&mut self, what: &str) -> Result<Option<Thing>, String>
```

What is there by its name, also outside of the picture.

## Player::appears

```rust
fn appears(&mut self, what: &str, most: f32) -> Result<[f32; 4], String>
```

Waits until something can be seen, and scrolls to it when it is there but outside of the picture.
