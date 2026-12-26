# src-tauri/src/ai/plan/transcript.rs

The recording written out for the model: a header, then one line per thing that happened, in time order. Pure and deterministic. What happened is collected in `context::moments`; this file only words it.

Times are seconds with one decimal on the document's clock, and points are 0..1 parts of the frame. The model answers in the same units, so it copies numbers instead of converting them.

## serialize

```rust
pub fn serialize(take: &Take, room: u32) -> String
```

### Inputs

- `take` - the recording.
- `room` - how many tokens it may take (`budget::room` minus the rest of the message). When everything does not fit, `thin::fit` joins lines until it does. The end is never left out.

### Returns

`clip <s>s, screen <w>x<h>` and the lines `click`, `layout ->`, `typing`, `quiet`, `idle`, `text field` and `says "..."`. `llm::prompt::LINES` explains each of them.

### Behaviors

- A click on a second monitor is given on that screen, not on the desktop (H1): `context::take` converts it.
- The same recording always gives the same text.

## line

One moment as a line. A joined one says how many it stands for: `4 bursts`, `3 stretches`.

## clicks

One click with its point and its region, or a count with the region most of them were in.

## frame_lines

```rust
pub fn frame_lines(times_ms: &[u32]) -> String
```

One line per picture sent along, `"\nframe <n> at <t>s"`, in the order they are sent. The images travel as a bare list, so without these the model cannot tell which moment one shows.

## region

```rust
pub(crate) fn region(x: i32, y: i32, w: u32, h: u32) -> &'static str
```

The name of the ninth of the screen a point is in, `"top-left"` to `"bottom-right"`. `narrate` uses the same names.

## fmt

Milliseconds as seconds with one decimal.
