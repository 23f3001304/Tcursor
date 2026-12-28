# src/editor/stage/mask/lookBoxes.ts

The boxes of a picked effect on the picture. They use the handles of the masks (`useMaskDrag.ts`).

## pickedLook

```ts
export function pickedLook(looks: readonly Look[], sel: string | null, tOut: number): Look | null
```

Over a clip that was moved an effect is in several pieces with one id. This is the piece showing at `tOut`, or the first.

## hasRect

```ts
export const hasRect = (k: Look): boolean
```

Whether it has a box of its own that means something. A box left over from an effect it was swapped for does not count, and one that somebody made only has a box when a formula asks for its place.

## boxesOf

```ts
export function boxesOf(k: Look | null): Rect4[]
```

The one place, or all the parts.

## asMask

```ts
export const asMask = (k: Pick<Look, "id" | "start_ms" | "end_ms">, rect: Rect4): EffectRegion
```

Dressed as a highlight without fades, so the masks' maths can place it. The box of an object that is being picked uses it too.

## boxOp

```ts
export function boxOp(k: Look, at: number, rect: Rect4): EditOp
```

The change that puts box `at` there and leaves the others.

### Behaviours

`lookBoxes.test.ts`.
