# src/editor/stage/objects/place.ts

From a place on the stage to a place in the recording, and back.

## Spot

```ts
type Spot = [number, number];
```

A place, x and y.

## screenPlace

```ts
function screenPlace(f: MaskFrame, w: number, h: number): Rect4
```

Where the whole recorded picture lies on the stage, with the zoom in it.

## camPanel

```ts
function camPanel(f: MaskFrame, w: number, h: number)
```

Where the webcam's panel lies. None when it is not on show.

## camPlace

```ts
function camPlace([x, y, w, h]: Rect4, [sw, sh]: Spot): Rect4
```

Where the whole picture of the webcam would lie, of which the panel shows a part.

## shareAt

```ts
const shareAt
```

A place as a share of a box.

## isOn

```ts
const isOn
```

Whether a share is inside of it.

## boxBetween

```ts
function boxBetween(place: Rect4, a: Spot, b: Spot): Rect4 | null
```

The box between two places. None when it is too small to be meant.
