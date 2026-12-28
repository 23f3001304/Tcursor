# src-tauri/src/ai/director/tools/seeing.rs

`see` and `see_motion`: looking at moments, and at movement.

## OF

Whether to show the draft with every edit, or the bare recording.

## PART

The part of the picture to show.

## LONGEST_MS

The longest stretch for `see_motion`.

## SEE

Up to nine moments as one picture.

## SEE_MOTION

A short stretch as frames at even steps of the finished video.

## At

A moment to show: on the recording's clock, or on the finished video's together with the recorded time for its label.

## look

Takes the pictures, crops them, and lays them out. Refuses after `MOST_PICTURES`.

## bare

Whether the recording was asked for.

## recorded

```rust
fn recorded(w: &Workspace, last: Option<u32>) -> Result<(), String>
```

Refuses to show the bare recording at a moment that lies in a scene.

## see

Moments that are not in the finished video are left out, and the answer says which. It never shows the nearest kept moment instead.

## motion

The two ends are turned into finished time and the steps are even there, so a speed change looks as fast as it is. The label of each frame is its time in the recording.
