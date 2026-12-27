# src/editor/stage/frame/held.ts

Something on the picture that has a frame of its own.

## Pose

```ts
export interface Pose { middle: Pt; half: Pt; turn: number }
```

Where it stands on the canvas, in its pixels, and by how many degrees it is turned.

## Changed

```ts
export interface Changed { pose: Pose; change: LookChange }
```

Where it would stand after a drag, and the change that puts it there.

## Held

```ts
export interface Held extends Pose { id; layer; title; size; ground; moved; grown; turned }
```

A free text or a graphic. The frame only knows this, and each of them says itself what a drag changes.
