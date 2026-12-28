# src-tauri/src/ai/director/check/voice.rs

What can go wrong with a narration.

## SLACK_MS

```rust
const SLACK_MS: u32 = 120;
```

What is not noticed yet.

## UNSEEN

```rust
const UNSEEN: usize = 10;
```

So many words without anything new in the picture are too many.

## spoken

```rust
fn spoken<'a>(doc: &'a EditDoc, clock: &Clock) -> Vec<(u32, &'a SoundItem, &'a Speech)>
```

Everything that is said and heard, in the order of the film.

## cut_off

```rust
pub fn cut_off(doc: &EditDoc, clock: &Clock) -> Vec<String>
```

Speech that goes on after the end of the video, with the word from which on it is lost.

## two_at_once

```rust
pub fn two_at_once(doc: &EditDoc, clock: &Clock) -> Vec<String>
```

Two that speak at the same time.

## news

```rust
fn news(doc: &EditDoc, clock: &Clock) -> (Vec<u32>, Vec<(u32, u32)>)
```

When something new comes into the picture, and the stretches in which it moves all by itself.

## unseen

```rust
pub fn unseen(doc: &EditDoc, clock: &Clock) -> Vec<String>
```

Long stretches of words on a scene during which nothing new is seen. On a recording the picture goes on by itself, so it is not looked at there.

## unsaid

```rust
pub fn unsaid(doc: &EditDoc) -> Vec<String>
```

Moments of a drawing that wait for a word nobody says.

## waits

```rust
pub fn waits(was: &EditDoc, now: &EditDoc, op: &Value) -> Option<String>
```

The same for one op, which is then refused with the words that are said there.
