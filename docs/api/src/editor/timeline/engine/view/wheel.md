# src/editor/timeline/engine/view/wheel.ts

Turns wheel events into zoom or sideways movement.

## WheelLike

```ts
export interface WheelLike { deltaX; deltaY; ctrlKey; metaKey; shiftKey; timeStamp }
```

## WheelMove

```ts
export type WheelMove = { kind: "zoom"; by: number } | { kind: "side"; px: number }
```

## WheelReader

```ts
export class WheelReader { read(e: WheelLike): WheelMove }
```

The wheel zooms. Shift or a sideways swipe slides. A pinch (Ctrl) always zooms. The direction of a swipe is decided once at its start, so it cannot switch job half way.

### Behaviours

`wheel.test.ts`: covers each of these rules.
