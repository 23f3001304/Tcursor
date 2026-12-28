# src-tauri/src/card/mod.rs

How much memory of the graphics card is free, and what may be done with it. Everything that puts a model onto the card asks here first: pictures, cutting out, 3D models, the eyes and captions. With too little free it paints smaller, works on the processor, or says so in plain words. It never fills the card.

## Card

```rust
pub struct Card { pub all: u32, pub free: u32 }
```

The memory of the card in MiB: all of it, and what every program together has left.

## Need

```rust
pub struct Need { pub least: u32, pub most: u32 }
```

What something takes, in MiB. With less than `least` it does not work, and more than `most` is no use to it.

## Way

```rust
pub enum Way { Card(u32), Unknown, Full(Card) }
```

How something is to be worked out now: on the card with so many MiB at most, on the card when nobody can tell what is free, or not on the card.

## nth

```rust
pub fn nth() -> Option<usize>
```

Where the card with the most memory comes in the list of Vulkan. `None` with one card only. Found once.

## only

```rust
pub fn only(c: &mut Command)
```

Tells a program which card to use, through `GGML_VK_VISIBLE_DEVICES`. Without it the 3D program took the graphics inside the processor, which counts the memory of the computer as its own: one step of the shape took 30 s there and 0.23 s on the right card.

## AGAIN

```rust
const AGAIN: u32 = 8;
```

How often it looks again at a card that is full.

## MOMENT

```rust
const MOMENT: Duration
```

The time between two looks.

## Card::now

```rust
pub fn now() -> Option<Self>
```

What it is at this moment. In tests always `None`, so that they come out the same on a busy computer; with the test bench it is real.

## Card::kept

```rust
pub fn kept(&self) -> u32
```

What always stays free: a sixth of the card, from 512 MiB up to 2.5 GB.

## Card::room

```rust
pub fn room(&self) -> u32
```

What may be taken now.

## Card::way

```rust
pub fn way(self, need: Need) -> Way
```

The way for a need with this much room.

## Card::said

```rust
pub fn said(&self) -> String
```

"1.2 of 16 GB".

## at_once

```rust
pub fn at_once(need: Need) -> Way
```

The way now, without waiting.

## way

```rust
pub fn way(need: Need) -> Way
```

The same, but it waits up to two seconds for a card that is full, because a program that has just ended gives its memory back a moment later.

## full

```rust
pub fn full(c: &Card, what: &str, least: u32) -> String
```

The error for something that only works on the card, with what is free, what it needs and what helps.
