# src-tauri/src/ai/director/check/rhythm/mod.rs

How a film that is mostly drawn feels when it runs. The finished video of the draft is drawn small, four times a second, and three things are named that a list of blocks does not show: pictures that are as good as empty, stretches in which nothing moves, and one layout that comes back again and again. A tidied recording is not judged by this.

## STEP_MS

```rust
const STEP_MS: u32 = 250;
```

The time between two pictures. A film of more than `MOST` of them is looked at in longer steps.

## EMPTY

```rust
const EMPTY: f32 = 0.0025;
```

Less of the picture than this holds something: a single small dot. It is named from `EMPTY_MS` on.

## STILL

```rust
const STILL: f32 = 0.0012;
```

Less of the picture than this changes from one picture to the next. It is named from `STILL_MS` on, and at the end of the film from `END_MS` on, because the last picture is read.

## ALIKE

```rust
const ALIKE: f32 = 0.5;
```

From here on two pictures have their things at the same places. Below `OTHER` they are different, and only what was different in between counts as coming back.

## runs

Neighbours of which the same is true.

## alike

The longest row of moments that come back to one layout, at least `APART_MS` apart.

## told

The three sentences for the AI, with times on the clock of the recording.

## rhythm

```rust
pub fn rhythm(w: &mut Workspace) -> Vec<String>
```

Looks at the film when at least half of it is scenes.
