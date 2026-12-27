# src-tauri/src/ai/director/check/cuts.rs

A click opens a dialog that fades in for a third of a second. A cut or a change-over that starts in that time shows the dialog half there, and a change-over even holds that picture still.

## FRAME_MS

One frame of the finished video, rounded up.

## FLASH_MS

A gap up to this long is seen as a flash.

## edges

```rust
fn edges(w: &Workspace) -> Vec<(String, u32)>
```

The recorded moments that people see at an edge, with the block they belong to: the picture that a change-over (place cut) holds, which is the last one before its start in the finished video, and the last picture before and the first after every cut. Moments that are the same are told once, with the change-over. A split alone changes nothing on the picture and is not looked at.

## halfway

```rust
pub fn halfway(w: &mut Workspace) -> Vec<String>
```

One line for each edge at which `Workspace::changing` finds the page half changed, with the click that changes it and the two times that are good: the click itself or before, and when the change is over.

## flashes

```rust
pub fn flashes(looks: &[Look], clock: &Clock) -> Vec<String>
```

One line for each gap in which the app flashes up between two pictures of one colour: after a text on a flat ground or a written change-over, and before the next text on a flat ground. The AI looks at one picture every half second or so and cannot see such a gap itself.

### Tests

`cuts_tests.rs` draws a dialog that fades in from 5.1 to 5.4 s after a click at 5 s.
