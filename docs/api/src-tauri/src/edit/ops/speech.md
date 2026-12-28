# src-tauri/src/edit/ops/speech.rs

The ops on what was said: laying it down, saying it again, pulling its ends, cutting it, and making captions from it.

## SHORTEST

```rust
pub const SHORTEST: u32 = 100;
```

The least of a block that stays, in ms.

## end

```rust
fn end(map: &TimeMap, start: u32, long: u32) -> u32
```

Where a piece of that length that begins there ends, on the clock of the recording. Cuts and changes of speed count.

## settle

```rust
pub(crate) fn settle(doc: &mut EditDoc)
```

Gives every block the end that its own length has in the film. Speech is never stretched, so a cut or a scene that moves changes only this.

## fine

```rust
fn fine(own: &Speech) -> bool
```

Whether the words and the file make sense.

## add

```rust
pub(super) fn add(doc: &mut EditDoc, start_ms: u32, own: Speech) -> Option<SoundItem>
```

A new block, on a row where nothing else is said. Nothing when it would begin after the film.

## both

```rust
fn both(old: &Speech, new: &Speech) -> Vec<(u32, u32)>
```

Every moment of what was said that the old and the new one share, by lining up the words.

## along

```rust
fn along(pairs: &[(u32, u32)], t: u32) -> u32
```

Where a moment of the old one lies in the new one.

## again

```rust
fn again(doc: &mut EditDoc, i: usize, new: Speech)
```

Puts something new in the place of what was said. On a scene everything goes along: what stood on a word stands on it again, and the scene and all behind it get longer or shorter. Over a recording only later speech makes room.

## pull

```rust
fn pull(doc: &mut EditDoc, i: usize, start: Option<u32>, stop: Option<u32>)
```

Moves a block, or leaves words away at the end that is pulled. Pulled out again, they come back.

## words

```rust
fn words(map: &TimeMap, s: &SoundItem) -> Vec<CaptionWord>
```

The words of a block on the clock of the recording.

## over

```rust
fn over(c: &Caption, s: &SoundItem) -> bool
```

Whether a caption stands while a block speaks.

## caption

```rust
pub(super) fn caption(doc: &mut EditDoc, only: Option<&str>)
```

Makes captions from the words of all blocks, or of one, in the place of the ones that are there.

## captioned

```rust
fn captioned(doc: &EditDoc, s: &SoundItem) -> bool
```

Whether the captions over a block are the ones that were made from it. Only those follow it.

## change

```rust
pub(super) fn change(doc: &mut EditDoc, id: &str, with: &mut SoundChange)
```

Carries out an `UpdateSound` on speech, and makes its captions again when they were made from it.

## split

```rust
pub(super) fn split(doc: &mut EditDoc, id: &str, at_ms: u32)
```

Cuts a block in two at a moment. Both keep the file and show only their part.
