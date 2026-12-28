# src/editor/stage/objects/light.ts

Draws the light on an object.

## Shape

```ts
interface Shape { img: CanvasImageSource; size: Spot; alpha: Uint8ClampedArray; }
```

A found shape as a picture, and how much of the object each point has.

## shapeOf

```ts
function shapeOf(img: HTMLImageElement): Shape | null
```

Reads it from the picture the Rust side has sent.

## litAt

```ts
function litAt({ size: [w, h], alpha }: Pick<Shape, "size" | "alpha">, [x, y]: Spot): boolean
```

Whether a place is on the object.

## Light

```ts
type Light = | { kind: "box"; at: Rect4; round: number } | { kind: "shape"; img: CanvasImageSource; at: Rect4; panel: { box: Rect4; round: number } | null };
```

A box, or a shape that lies on the screen or on the webcam's panel.

## shineOn

```ts
function shineOn(ctx: CanvasRenderingContext2D, w: number, h: number, l: Light): void
```

Darkens everything but the object and draws a line a little outside of it.
