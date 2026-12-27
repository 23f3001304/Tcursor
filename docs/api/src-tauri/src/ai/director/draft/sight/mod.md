# src-tauri/src/ai/director/draft/sight/mod.rs

What the director knows about the recorded screen, found when it is first asked for and then kept.

## SAME_MS

Moments closer together than this are one screen.

## AFTER_MS

When a click is looked at again to see what came of it.

## BEFORE_MS

How long before a click the screen is looked at.

## LEAST

The smallest change that counts. Below it is a blinking line or a highlight.

## MOST_CHANGES

How many changed things are told for a click.

## PAUSE_MS

Typing goes on as long as no pause between two keys is longer than this.

## TARGET

A thing that a click can be meant for is smaller than this.

## Sight

Screens and clicks that were looked at already, and the zooms that were worked out from a box: nothing better was found for those, so `shown` names no cuts for them.

## target

The thing a click was meant for: a surface as it was before the click, or the one it turned into.

## Workspace::screen

Everything on the recorded screen at a moment.

## Workspace::read

Everything on one frame.

## Workspace::keep

Remembers a screen for its moment.

## Workspace::happening

What a click hit and what it changed. The next click ends the time in which it can do so.

## HALFWAY

A page that differs by more than this part of the screen from what it was and from what it becomes is on its way.

## Workspace::changing

```rust
pub fn changing(&mut self, ms: u32) -> Option<(u32, u32)>
```

The click that is changing the page at this moment, with when it came and when the change is over. It compares the picture at that moment with the one before the click and the settled one. `None` when it is still the old page or already the new one. Typing is no such change.

## Workspace::typed

When the typing that began soon after a click is over, or the start when there was none. A zoom stays at least that long.

## Workspace::window

Where the recorded picture lies in the finished one, before any zoom.

## Workspace::during

The things on the screen while a zoom rests, early and late.

## Workspace::shot

The framing for a part of the screen between two moments, no closer than `closest`.

## Workspace::shown

What a zoom of the draft shows while it rests. `None` for one that follows the pointer.

## Workspace::shots

All zooms of the draft that stay in one place, with what they show.
