# src/editor/timeline/model/layoutTrack.ts

The preview's mirror of the export's `LayoutTrack` (`src-tauri/src/export/scene/layout.rs`): which layout is active at a given output time, cross-faded across segment boundaries, plus the shared easing evaluator every per-frame TS mirror uses. Export is the source of truth; this only drives the live canvas preview, so both must change together.

**T34 L2: zero pose math here.** A segment carrying an `Arrangement` is resolved in Rust, once, into `LayoutPresets.segs` (`src/shared/ipc.ts`) - this file only picks, per segment, between that per-segment override and the segment's own preset lookup (`resolvedPanelsFor`). No pose is ever derived on the TS side; that stays the project rule (core logic once, in Rust).

## ResolvedPanels

```ts
export interface ResolvedPanels { screen: PanelRectDto; cam: PanelRectDto }
```

One resolved panel pair - a segment's own `segs` override (a posed T34 arrangement, resolved once in Rust), its preset's own panels, or a blend of two pairs. The internal currency `layoutAt` passes around instead of a full `LayoutPresetDto` (which also carries `arrangement`, unused here).

## ease

```ts
export function ease(name: string, p: number): number
```

Map progress `p` (clamped to `[0,1]`) through the curve named by an easing wire-name. **This is the only place easing is evaluated in TypeScript** - `layoutAt` below and `camMoveAt` (`stage/camera/cameraMoves.ts`) both call it, and it is exported for exactly that reason.

It mirrors `crate::export::camera::ease`, not `export::easing::ease`: `camera::ease` is the one the export actually runs (`CameraSim`, `LayoutTrack`, `SpotlightSim`), and it is the one whose `Smooth` is smoothstep and whose `Spring` really overshoots.

- `linear` - identity.
- `spring` / `spring(stiffness,damping[,mass])` - a real damped harmonic oscillator, delegated to `spring` (`src/shared/math/spring.ts`), which mirrors `export::spring`. `springOf` resolves both spellings - the bare word means `SPRING_DEFAULT` - and it is checked BEFORE the named curves so a parameterised spring cannot fall through to smooth. Underdamped params overshoot past 1 and ring down; critical and overdamped ones are monotone.
- `keys(t v in_dx in_dy out_dx out_dy mode, ...)` - a hand-drawn curve from the motion editor, delegated to `parseKeys`/`evalKeys` (`src/editor/motion/keys.ts`), which mirror `export::keys`. Checked before the named curves for the same reason the spring is: a curve the graph wrote must never fall through to smooth. Its VALUE is not clamped - a key may sit below 0 or above 1 and the ramp anticipates or overshoots - so this is the one arm that can return outside `[0,1]` other than the spring. A malformed `keys(...)` parses to `null` and falls through to the smooth default below, exactly as `valid_easing` would coerce it.
- `ease_in` / `ease_out` / `ease_in_out` - quadratic accelerate / decelerate / symmetric.
- `cubic(x1,y1,x2,y2)` - a custom bezier, delegated to `evalCubic` (`src/shared/math/cubicBezier.ts`), which mirrors `export::cubic::eval`.
- anything else - smoothstep (`p^2(3-2p)`), the `smooth` default. An unparseable name landing here matches `valid_easing`'s coercion on the backend, so a bad string renders as the same curve it will be stored as.

`toKeys` (`motion/keys.ts`) converts the arms above that have an exact bezier equivalent into keys form, so the graph editor can start a drag from any of them; it deliberately accepts only the wire names THIS function accepts, so the two can never disagree about what a string means.

Zoom easing never reaches this function: the zoom camera curve arrives pre-baked from Rust as `camera_track`.

## fitDurations

```ts
export function fitDurations(tin: number, tout: number, span: number): [number, number]
```

TS mirror of Rust `fit_durations` (`src-tauri/src/export/camera/mod.rs`), which `LayoutTrack` applies to every segment at construction. Shrinks a segment's entry+exit proportionally so that together they fit inside its own span; a pair that already fits is returned untouched, as is `(0, 0)`.

`layoutAt` puts every segment through it (via the internal `fittedOf`) before reading either duration - `panelsAt`, `enters` and `exits` all use the fitted pair, so they cannot disagree about how long a transition is. `Math.fround` mirrors the f32 arithmetic the export truncates, so both sides land on the same millisecond.

**Why it exists.** Nothing clamped a segment's transitions against its own length, so a segment shorter than its entry never reached its own scene, and whatever blended off it next started from a scene that had not been reached. The frame jumped at the boundary: on a 200ms segment carrying a 350ms entry, `screen[0]` snapped `0.3409 -> 0.5000` in a single frame. An entry+exit that together outlasted the span had a second form of it, running the exit underneath the entry so the panel lurched most of the way to the successor the instant the entry expired.

## layoutOver

```ts
export const layoutOver: (segs: readonly LayoutSeg[], t: number) => LayoutSeg | null
```

The layout segment that shows at `t`, or `null` in a gap. Layouts may overlap: the one that starts last is on top, and of two that start together the shorter one is. It only covers the longer one for its own span, which carries on afterwards. The export sorts the same way (`LayoutTrack::from_segs`). The Layout page uses it to know which segment a click changes.

## layoutAlone

```ts
export function layoutAlone(seg: LayoutSeg, presets: LayoutPresets, t: number,
  canvas: [number, number]): PreviewLayout
```

One segment's own settled panels, with no blend in or out. The stage draws this while a layout is arranged by hand, so the picture and the handles use the same rects. `t` only picks the source span.

## layoutAt

```ts
export function layoutAt(segs: LayoutSeg[], presets: LayoutPresets | null, t: number,
  canvas: [number, number]): PreviewLayout | null
```

The take's SOURCE SPAN is resolved once here (`sourceSpans.ts`'s `spanAt`) and applied to whichever panel pair the layout track lands on: the screen rect is squeezed to the aspect of the display actually on screen (`fitPanel` - the identity outside a mid-take display switch) and the span's crop rect rides out as `PreviewLayout.src`. Spans and layout segments are orthogonal - WHICH display is on screen versus WHAT shape its panels take - so they compose here rather than in the segment blend.

The active layout at output time `t`, mirroring `LayoutTrack::scene_at` exactly. Returns `null` when the presets have not loaded yet (the caller falls back to the static `PreviewLayout` from the backend).

### Rules

- A segment is active only INSIDE `[start, end)`. Outside every segment - a gap, or before the first / after the last - the base `screen` preset applies ("empty means default").
- When segments overlap, the latest-STARTING containing one wins, and of two that start together the shorter one.
- A segment's own panels are `resolvedPanelsFor(X, presets)` (see below) - its own `segs` entry when it has one, else its preset.
- **Every blend starts or ends at what is ON SCREEN on the other side**, never at another segment's settled panels: `panelsAt` calls itself one millisecond before the segment starts, or at its `end_ms`. A short layout on top of a long one that is still arriving therefore leaves from the half-way picture and hands back to the half-way picture. Reading the other segment's settled panels instead made the picture jump by up to a thousand pixels in one frame.
- **Fitting.** A segment's `transition_ms`/`transition_out_ms` are first shrunk to fit its span (`fitDurations` above, mirroring what Rust's `from_segs` stores). Every rule below reads the FITTED pair, never the raw doc values.
- **Entry.** Within the fitted entry of `start_ms`, the panels cross-fade from what was on screen at `start_ms - 1` using the segment's own `easing`. It only runs when the segment was on top at its own first moment (`enters`): one that comes into view because the segment above it ended was never seen starting, so it must not play its arrival again. Checked first; because the pair was fitted, the entry always completes inside the segment, so the segment genuinely arrives at its own scene before anything blends off it.
- **Exit.** Within the fitted exit of `end_ms`, it cross-fades from this segment toward what is on screen AT `end_ms` (the next segment if gapless, the longer one under it, else the base `screen`), using `easing_out`, with the fraction reaching exactly 1 AT `end_ms` - so it lands on the successor's pose rather than jumping to it. It only runs when the segment is still on top at its last moment (`exits`). `transition_out_ms` of `0` is a hard cut - what a doc saved before this field existed deserializes to, so old projects render unchanged. A segment the user creates today is seeded symmetric instead (`NEW_LAYOUT_TRANSITION_MS`, `api.md`), which is what makes a layout effect ease back OUT rather than snap.
- **Overlap rule.** If the segment on screen at `end_ms` STARTS there and plays its own entry, that entry WINS and the exit stands down. One blend at a time, deterministically - gapless back-to-back segments stay seamless (the successor's entry already blends FROM this segment) instead of double-blending or jumping backwards at the boundary. The exit therefore only takes visible effect falling into a gap, back into a longer layout under it, or into a successor that hard-cuts in.

`enters` and `exits` are also what keep the recursion finite: an entry only ever looks back to an earlier moment, an exit only forward, and the two conditions rule out a pair that would send each other round in a circle.

This file does not size the webcam beyond what the panels say. The zoom's camera action and the camera keyframes come after it, in `frameCam.ts`.

### Behaviors

`layoutOverlap.test.ts` ports `scene/layout_overlap_tests.rs`: nine ways a short layout can sit on a long one, sixty random piles of four, and a chain of hard cuts and long exits. None of them may move more than 40 px, or 4% of opacity, in a millisecond.

### resolvedPanelsFor

```ts
export function resolvedPanelsFor(seg: LayoutSeg | null, presets: LayoutPresets): ResolvedPanels
```

`seg`'s resolved panels: looks up `presets.segs` by `seg.id` (a flat `.find`, since a doc's `layout` array is small) and uses that entry's `screen`/`cam` when present, else falls back to `presetOf(presets, seg.layout)`'s panels - PER PANEL, not just per segment, so a `segs` entry that only overrides one field (not produced today, but not assumed against either) still resolves something sane rather than `undefined`. `seg === null` (the gap/outside-every-segment case) always means the base `screen` preset, with no per-segment id to look up.

### Interpolation

`lerpPanel` mirrors the Rust `lp`: rect, radius, alpha and ring width all cross-fade continuously, but `ring_color` SNAPS to the destination's colour at the midpoint - an RGB lerp mid-transition looks muddy and the export never blends it either. It builds on `lerpN` - the plain linear interpolation, imported from `../stage/canvas/sourceSpans.ts` (documented there) rather than redefined here, since `spanAt`'s `fit` cross-fade needs the identical one-liner.

`toPreviewLayout` collapses the resolved (screen, cam) pair into the `PreviewLayout` the canvas draws, passing `canvas` through unchanged (a cross-fade never changes the backing-store size, only the panel rects inside it).

### Used by

- `src/editor/hooks/stage/compositeFrame.ts` - resolves the frame layout every composited frame.
- `src/editor/stage/mask/maskFrame.ts` - the same layout for the mask's drag box and the Move-mode webcam handle.

Both are EXPORTED as of T34 L3: stage arrange mode needs a segment's STEADY-STATE panels - what it resolves to outside any transition - to frame and to start a drag from, and re-deriving that beside `layoutAt` would be a second place for the per-segment-override-vs-preset rule to live. `useArrangeDrag` and `LayoutInspector` both call this one - as of T34 L4, so does `src/editor/timeline/lanes/LayoutLane.tsx`'s `useLayoutLaneRegions`, which attaches each layout pill's resolved panels for its thumbnail (`arrThumb.ts`/`LayoutLane.tsx`).
