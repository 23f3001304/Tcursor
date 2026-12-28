# src/editor/stage/mask/useStageMask.ts

The one line `useStageEngine` needs to have a mask drag box: which region the box is on, and whether this pointer mode owns the stage at all.

**Why it is its own file.** `useStageEngine` is the stage's composition root and sits at 198 of its 200-line budget; the selection lookup, the three-way mode gate and the frame resolution are mask logic, not engine logic, and putting them here keeps the engine a list of calls rather than a place where one feature's rules live. It is the same reasoning that keeps the drag itself out of `Stage.tsx`.

## pickedMask

```ts
export function pickedMask(effects: EffectRegion[], sel: string | null, tOut: number): EffectRegion | null
```

The picked mask, or `null` for a spotlight or anything else. A mask over a clip that was moved comes back from `remapDoc` as several pieces with one id; this is the piece showing at `tOut`, or the first when none is.

- `puts the handles on the piece of a mask that is showing (a moved clip splits it in two)`

## OtherBox

```ts
export interface OtherBox { n: number; box: MaskPx; onDown: (e: React.PointerEvent) => void }
```

A box of the picked effect that has no handles at the moment, with its number.

## useStageMask

```ts
export function useStageMask(p: StageProps, canvasW: number, canvasH: number, tOut: number,
                             dirtyRef: RefObject<boolean>, arranging: boolean):
  ReturnType<typeof useMaskDrag> & { others: OtherBox[]; n: number | null; frame: MaskFrame }
```

Resolves the selected mask and the frame it is drawn in, calls `useMaskDrag` with both, and returns that hook's result.

**Boxes of effects** (`lookBoxes.ts`) go through the same hook, dressed as a mask. An effect with several parts has one box with handles; the rest come back as `others`, and a press on one makes it the active box and starts the drag. `frame` is the frame of this instant, which the free texts need too. `n` is the number of the active box, or `null` when there is only one.

**Three decisions live here and nowhere else.**

1. **Which region.** `pickedMask(p.effects, p.sel, tOut)` - the selected effect, unless it is the spotlight, which has no drag box - or else the box of the picked effect of the catalogue. `null` when nothing is selected or the selection is some other lane's clip.
2. **Whether the mode is live.** `p.moveMode || arranging || p.aimMode || !!p.picking.pick ? null : selMask` - the mask box is the FOURTH exclusive stage pointer mode, so it stands down whenever aim, Move, arrange or picking an object owns the pointer. Disabling it by passing `null` rather than by skipping the call is what keeps the hook count constant across renders; `useMaskDrag` with no effect yields no box and no live listeners.
3. **Which frame.** `maskFrameAt(p, tOut, canvasW, canvasH, null)` - **the overlay shares the painter's frame.** `drawCompositeFrame` paints the mask with the layout-segment-and-camera-move-resolved `frameLayout` and the live `camAt(track, tOut)` (a highlight through `maskDraws`; a blur or pixelate through `drawPreview`, which takes the same pair); this hook now hands `useMaskDrag` the same pair, from the same function, so the box and the blur are one projection rather than two. It used to pass `p.layout` and a hard-coded `{ cx: 0.5, cy: 0.5, scale: 1 }`, which put the box a factor of the live zoom away from the blur - and the drag arithmetic with it, since `onHandleDown` derives its pixels-per-fraction from the same geometry.

The pair is `useMemo`d on the ten values `maskFrameAt` reads - the track, the layout and its presets and segments, the camera moves, the zooms and their settings, `tOut` and the canvas size - so it is one stable object per instant rather than a new one per render: `onHandleDown`'s dependency list holds `layout` and `cam`, and a fresh identity each render would rebuild the callback under the pointer.

*Why the drag pose is `null`.* The hook carries an `INVARIANT` block saying it: the overlay is off in move mode and while arranging, which are the only two states in which the painter draws a different frame: Move mode adds a drag pose, and arranging draws one layout alone.

`arranging` is passed in rather than derived because `useStageEngine` has already computed it for its own uses, and computing `p.arrangeSeg !== null` twice invites the two copies to disagree.

### Used by

- `src/editor/stage/useStageEngine.ts` - one call, whose result is returned as `mask` for `Stage` to render as `MaskOverlay`.
