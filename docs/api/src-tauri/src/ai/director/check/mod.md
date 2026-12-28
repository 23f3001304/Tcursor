# src-tauri/src/ai/director/check/mod.rs

What usually goes wrong in an edit, found by rules and not by the AI. It knows the times of everything, which nobody can read off a picture.

## free

What only a free text can do wrong. See `free.md`.

## drawn

What only a graphic can do wrong. See `drawn.md`.

## carried

What goes on from one graphic into the next. See `carried.md`.

## example

Sentences of a ready-made graphic that were never changed. See `example.md`.

## cuts

Edges that meet a page in the middle of a change. See `cuts.md`.

## crowd

Too much at once. See `crowd.md`.

## plain

Films that are little more than their window. See `plain.md`.

## rhythm

How a drawn film feels when it runs: empty pictures, dead stops, one layout again and again. See `rhythm/mod.md`.

## heard

Silence and too many sounds. See `heard.md`.

## pace

Times. See `pace.md`.

## zooms

What zooms really show. See `zooms.md`.

## sketched

A film out of graphics without a storyboard. See `sketched.md`.

## voice

What can go wrong with a narration. See `voice.md`.

## MOST_LINES

Lines of one kind that are written out before the rest is only counted.

## check

```rust
pub fn check(w: &mut Workspace) -> Vec<String>
```

One line for each problem, with the ids it is about and a way out, the plain mistakes first.

Scenes with nothing on them are named too (`scenes::empty`).

## few

Shortens a long list of one kind.

## place

The place of an effect in the catalogue.

## called

An effect with its id and its name.

## meet

The stretch two stretches share.

## Words

Words on the picture that somebody has to read, and for how long they stand there.

## count

The number of words.

## words

All of them: the texts, the effects that write words, and the free texts.

## during

A stretch in words.

## of

The blocks of one kind.
