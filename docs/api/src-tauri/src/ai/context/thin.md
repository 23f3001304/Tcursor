# src-tauri/src/ai/context/thin.rs

Making the story of a long recording fit. Too much to say is said more briefly, never left off the end: a model that sees only the first part of a take edits only the first part.

## fit

```rust
pub fn fit(moments: Vec<Moment>, fits: impl Fn(&[Moment]) -> bool) -> Vec<Moment>
```

Returns the moments unchanged when they fit. Otherwise, in this order, stopping as soon as they do:

1. Text fields go. They are hints.
2. Typing, quiet and idle stretches close together become one line with a count.
3. Clicks close together become one line with a count.
4. Speech lines are joined, and what is over `SAID_MAX` is shortened.

"Close together" starts at 2 s. When all four are not enough it doubles and they run again, up to the length of the recording, by which time each sort is a handful of lines. It gives up there rather than drop anything.

### Behaviors

- Every click is still counted after joining, and the last moment's time survives at every step.
- A steady stream of clicks is told in stretches (`LINE_GAPS`), not as one line over the whole hour.

## merge

One pass: a moment joins the last one of its own sort when the gap between them is at most `gap` and the joined line would last at most `LINE_GAPS` gaps. Other sorts in between do not matter.

## join

Adds the second moment's content to the first: counts are added, clicks are listed together, speech is concatenated up to the cap.

## FIRST_GAP_MS

2000, where joining starts.

## LINE_GAPS

5. The longest a joined line may be, in gaps.
