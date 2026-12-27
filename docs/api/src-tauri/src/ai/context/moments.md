# src-tauri/src/ai/context/moments.rs

The recording as a list of things that happened, in time order. `plan::transcript` writes them out and `thin` joins them when there are too many.

## Moment

```rust
pub struct Moment { pub from: u32, pub to: u32, pub what: What }
```

One thing that happened, on the document's clock. `from == to` for an instant.

## Moment::new

The plain constructor.

## What

```rust
pub enum What { Clicks(Vec<(f32, f32, &'static str)>), Layout(String), Typing(u32), Quiet(u32), Idle(u32), Field, Said(String), Stir(String) }
```

- `Clicks` - one or more clicks, each with its point as parts of the frame and its region's name.
- `Typing`, `Quiet`, `Idle` - carry how many stretches the moment stands for: 1 as collected, more after `thin` joined some.
- `Field` - the pointer rests on text. A hint, and the first thing dropped when space is short.
- `Said` - what the captions say.
- `Stir` - the screen changes without a click: what and where, in words. Only the director adds these (`ai/director/draft/sight/stirs.md`), because it takes a look at the whole film.

## collect

```rust
pub fn collect(take: &Take) -> Vec<Moment>
```

Every moment of the take, sorted by start. Nothing is left out here, however long the recording is.

## typing_bursts

Key times joined into bursts when less than a second apart. A single key is a shortcut, not typing, and is left out; it still counts as something happening in `still`.

## still

```rust
fn still(take: &Take) -> (Vec<(u32, u32)>, Vec<(u32, u32)>)
```

Returns `(quiet, idle)`. Both start from the gaps of `STILL_MS` or more in which the mouse and the keys do nothing, with the start and the end of the clip as edges, so dead air at either end counts.

- Quiet: also silent (`Take::silence`; with no sound recorded every gap is silent) and with nobody being quoted by a caption, for at least `QUIET_MS`. These are safe to cut.
- Idle: the rest. Nothing moves, but there is sound, which is usually the person talking.

*Why they are two:* a gap used to be measured on the mouse alone, so ten seconds of typing read as idle and "cut the dead air" would have cut the typing.

## without

Spans minus other spans, keeping pieces of at least `min`.

## talking

When somebody speaks, from the captions. Word times are used when there are any, since a caption stays up through the pauses between its words.

## fields

Stretches in which the pointer is a text cursor. The track stores a sample only when the cursor CHANGES, so a stretch ends at the next sample, or at the end of the clip. Under `MIN_FIELD_MS` it is the pointer crossing some text.

## said

The captions joined into lines: a caption that follows within 0.8 s goes on the same line until `SAID_MAX` characters. A single caption longer than that is shortened by `clip_text`.

## clip_text

```rust
pub fn clip_text(s: &str, max: usize) -> String
```

`s` cut at a word boundary to at most `max` characters, with "..." when something was cut.

## STILL_MS

2000. Shorter gaps are normal mouse movement.

## QUIET_MS

1500. A shorter pause is part of how people speak.

## SAID_MAX

140 characters of speech on a line.
