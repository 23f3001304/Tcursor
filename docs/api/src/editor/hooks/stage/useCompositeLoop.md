# src/editor/hooks/stage/useCompositeLoop.ts

The Stage's single `requestAnimationFrame` loop. Reads the live time, jumps and rate-adjusts the three media elements over the edit's cuts and speed spans, keeps the webcam/audio roughly synced to the screen video and the added sounds beside the film clock (`follow`), and - on a tick that is actually going to paint - hands the frame to `drawCompositeFrame` (`compositeFrame.ts`), which owns the whole picture. This file is the clock and the media; that one is the paint.

## useCompositeLoop

**Time remap (two clocks per tick).** The loop takes `mapRef` (the `TimeMap` from `useTimeMap`). The media, the clicks, the ripples and the cursor run on clip time `t`; `tOut = outOf(map, t)` is what `camAt`, `layoutAt`, `frameCamLayout`, `resolveSpotlight` and a video background read, because the camera track and every region arrive on the output clock. While playing, `playbackAction` jumps all three media over a cut (and skips that frame's composite, so no frame from inside the cut ever shows) and sets `playbackRate` to the containing speed span's factor; `isCutJump` keeps the spotlight sim from resetting on that jump, as the export keeps its own across a cut too. The pointer's trail and lean do start afresh there (`skipsSource`), as in the export. The FX-overlay request block lives in `fxRequestTick.ts`, the parameter types in `compositeLoopRefs.ts`, and everything this loop draws in `compositeFrame.ts`.

**Two modes, decided per tick by `needsOutClock(map)` (Batch 4 T6).** With no clips or one, this loop is byte for byte the loop that shipped: the screen element is the master clock (`t = sv.currentTime * 1000`), `playbackAction` is the only thing that seeks it, and `playback.test.ts`'s five pinned cases are still the whole contract. `step` is `null` on every one of those ticks - whenever `needsOutClock` is false OR playback is paused - so there is no line in the single-clip and paused paths that is not the line that ran before. With a second clip contributing frames the loop keeps its own output clock in `outClockRef` and hands it to `clipTick` (`../../stage/transport/outClock.md`) with the element's current time: the clock says which segment is playing, the element says where inside it, and the answer carries the clip instant to draw, the exact output instant, an optional seek and `ended`. A seek is taken exactly where a cut's already was (all three media elements move, that tick's composite is skipped), and it only ever happens at a NON-contiguous join, so an in-order split or a speed edge costs nothing at all. The clock is element-slaved rather than advanced by wall time on purpose: the loop reads no `performance.now()`, because a wall clock plus a 30-to-120 ms WebView2 seek is the re-seek loop that page documents. While paused, or while playing in single-clip mode, `outClockRef` is re-synced from `outOf` every tick, so a split applied mid-playback flips the mode on with the clock already right.

**An edit under a playing multi-clip take re-derives the clock once.** The resync condition carries a third term, `map !== lastMapRef.current`. Any op that rebuilds the time map - an edge drag or a reorder from the Clips lane, the Clip inspector's Order picker, a director op - hands this loop a new `TimeMap` object (`useTimeMap` memoises on `[doc, fullDurMs]`, so the identity changes exactly when the document does, never per render). Without the term the clock kept the instant it held under the OLD map, which now names somewhere else entirely: `clipTick` then found the element nowhere near that instant's segment, took its stray branch, and seeked all three media elements to `clipOf(newMap, oldOut)`. Worked on the pinned case: a two-clip take played in reverse order, the element at source 1000, output 4000; reordered back into source order that same source instant is output 1000, but the clock still said 4000, whose source is 4000 - a three-second jump into material the user was not playing. With the term the clock is re-derived from the ELEMENT (`outOf(map, sv.currentTime * 1000)`) on the one tick the map changes, and the next tick is an ordinary in-segment tick with no seek. No wall clock enters the loop; a single-clip document already resynced every tick, so this term can only fire where a clip list exists.

```ts
export function useCompositeLoop(refs: CompositeLoopRefs): void
```

### Inputs

All inputs are `RefObject`s (not plain values) so the one long-lived `rAF` loop always reads current state without re-subscribing - `useStageEngine` (`../../stage/useStageEngine.md`) owns the refs (via `useSyncRefs` for the shared ones) and this hook only reads them each tick. See `useStageEngine.md` and `stageProps.md` for what each one holds; `dirtyRef`, `bgRef`, and `spotSimRef` are the engine's own refs (paused-frame dirty flag, the whole background state - still image plus any video/GIF asset, see `stage/canvas/stageBg.ts` - and the spotlight sim state). `spotSimRef` is created in `useStageEngine` rather than here (unlike the sibling `useRef`s under Notes below) specifically so the engine can ALSO reset it from its own `[effects]` effect (`spotlightEffectsKey`, M9) - a case this loop's own reset (Implementation step 2) can't see because it never fires `t`.

- `dragPoseRef: RefObject<CamPose | null>` - set by `Stage`'s Move-mode drag handle while the user is mid-drag; `null` the rest of the time. When non-`null` it takes precedence over `camMoveAt(cameraMovesRef.current, t)` entirely, so the PiP tracks the live pointer position every frame without writing to the backend - the drag only commits a real `camera_moves` keyframe on pointer-up.
- `arrangeSegRef: RefObject<LayoutSeg | null>` - the layout being arranged by hand, or `null`. While it is set the frame shows that layout alone, without zoom, camera moves or the Move draft (`compositeFrame.md`). `camDraftRef` is never written, so an unsaved Move drag survives arranging.

- `captionsRef` / `capStyleRef` / `accentRef` - the caption track (`outDoc.captions`, OUTPUT clock), `doc.settings.captions` and `doc.settings.ui.accent`. The same three inputs Rust `FrameRenderer::composite_at` hands `captiondraw::overlay`, so the preview and the export are fed identically. A caption or style edit is a doc change, so it already reaches this loop through `Stage`'s `drawDeps` and repaints a paused frame.

- `onSeekRef: RefObject<(ms: number) => void>` (Batch 4 T6) - the editor's own scrub callback (`useEditorCallbacks.ts`: `setPlaying(false); setTimeMs(ms)`), which the loop calls with the last shown clip instant on the tick `clipTick` reports `ended`. It is how playback stops at the end of a REORDERED take: the editor's own end rule (`onTime`'s `ms >= trim.outMs`) is on source time, and the last clip of a reorder ends in the middle of the recording, so nothing there would ever fire. It reaches this hook the way every other live value does, through `useSyncRefs`; `Stage` never calls it itself.

`pictureRef` comes from `useEnginePicture` (`engine/useEnginePicture.md`): the engine's own picture for a moment, paused or playing, when it has one.

### Returns

`void` - side-effect only; starts the loop on mount, cancels it on unmount.

### Implementation

1. Each tick: if paused and nothing is `dirtyRef`, skip entirely (the idle/interaction-lag fix - an open-but-idle editor shouldn't burn 60fps redrawing a static frame).
2. Read the time (`clipTick`'s answer in out-clock mode, else `sv.currentTime` while playing, else `timeRef`). A discontinuous jump since the last tick (`|t - lastFrameTRef| > 200` or `t` went backward - a seek/scrub, not natural playback advance) empties the pointer's trail, resets its motion-tilt filter (`resetTilt`, `../stage/cursor/cursorTilt.ts` - the mirror of Rust `Cursor::reset`, so the cursor never arrives somewhere else still leaning from the gesture before it) AND resets `spotSimRef` (M9) - `resolveSpotlight`'s handoff transitions run in MEDIA time, so a sim left mid-transition across a jump would keep easing toward a driver that's no longer relevant at the new `t`. Over a cut or a change of clip (`skipsSource`) only the trail and the lean start afresh. A paused repaint of the same moment empties the trail too: it means an edit moved the picture, and the trail holds places in the old one. Throttle the `onTime` report to ~16fps (the tick that reports `ended` calls `onSeek` instead, which stops playback), nudge webcam/audio back in sync if they've drifted. The tilt filter is then stepped with the OUTPUT-clock delta (`tOut - lastOutTRef`, 0 on a jump), never the clip-time one: its positions come off the output-clock track and Rust hands its own filter the exact output frame period, so a clip delta inside a speed span read the lean at 1/factor of the export (bug sweep 2026-09-15).
3. Get the canvas 2D context and call `drawCompositeFrame(ctx, c, sv, refs, scratch, play, t, tOut, dtOut)` - every pixel of the frame, documented in `compositeFrame.md`.

### Behaviors

`useCompositeLoop.test.tsx`, jsdom, the hook mounted in a bare harness component with a stubbed `requestAnimationFrame` so each tick is driven by hand, fake media objects (`{ currentTime, playbackRate }`) so the assertion is the seek itself, and `canvasRef.current` null so the tick stops before the paint.

- `re-derives the clock from the element when an edit rebuilds the map under a playing take` - one paused tick to sync the clock, one playing tick to prove it is steady (no element moves), then a new map object under the still-playing loop: all three elements stay where they were. The pre-fix loop moved them from source 1000 to source 4000 on that third tick.
- `keeps the trail while it plays on and drops it on a seek` / `drops the trail at a cut, as the export does, and keeps the spotlight going` / `drops the trail when an edit repaints the same moment`.

### Notes

- `lastReportRef`, `lastFrameTRef`, `lastOutTRef`, `outClockRef` and `lastMapRef` are private to this hook: they are the loop's own memory of the last painted tick, plus (T6) the output clock itself, which holds `clipTick`'s UNROUNDED `tOut` so the segment arithmetic never accumulates a rounding error and only the painter's copy is rounded, plus the identity of the map the last tick ran on. The draw's scratch state (the two canvases, the tilt filter and the five FX-request refs) is one `newFrameScratch()` object created once here and handed to every `drawCompositeFrame` call - see `compositeFrame.md`.
- The effect's dep list is empty on purpose (the `eslint-disable` above it): every input is a `RefObject`, so one long-lived loop always reads current state and never re-subscribes. `refs` itself is captured from the first render, which is safe for the same reason.

In a scene the media rests and `sceneTick` moves the playhead on; when the recording comes back it is sought and played again.

## LONGEST_TICK_MS

```ts
const LONGEST_TICK_MS = 200;
```

A longer pause between two pictures, as after the window was hidden, does not make a scene jump.
