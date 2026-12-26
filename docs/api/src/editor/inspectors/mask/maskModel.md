# src/editor/inspectors/mask/maskModel.ts

The numbers of a mask, and the swap between blur and squares.

## CoverKind

`"blur" | "pixelate"`, the two that hide something.

## Rect

`[left, top, width, height]` as shares of the picture.

## maskLook

```ts
export function maskLook(e: EffectRegion): { strength: number; corners: number; soft: number; rect: Rect }
```

What the sliders show, in percent. A value the mask does not set shows the core's default for it.

## withSide

The rect with one of its four numbers replaced.

## nextEffectId

```ts
export function nextEffectId(effects: readonly EffectRegion[]): number
```

The number the core will give the next effect. It mirrors `next_effect_id` in `src-tauri/src/edit/ops/effects.rs`: one more than the highest `e<number>`, or the count of effects when there is none.

## coverWith

```ts
export function coverWith(kind: CoverKind, picked, all): { op: EditOp; ids: string[] }
```

Swaps the kind of every picked mask. No op changes a kind, so this is one batch: add the new masks, copy place, strength, edges and fades onto them, remove the old ones. The copy has to name the new masks before they exist, which is what `nextEffectId` is for. One batch is one undo step. `ids` are the new masks, to pick afterwards.
