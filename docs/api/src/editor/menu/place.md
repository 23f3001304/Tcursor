# src/editor/menu/place.ts

Keeps popups inside the window.

## Placed

```ts
export interface Placed { left: number; top: number; origin: string }
```

`origin` is the clicked point relative to the box, so it grows from there.

## placeBox

```ts
export function placeBox(
  at: { x: number; y: number; up?: boolean }, box: { w: number; h: number }, win: { w: number; h: number },
): Placed
```

Opens at the point, 8px in from the window edges. It goes above the point when `up` is set, or when it would not fit below and does fit above.

## placeBeside

```ts
export function placeBeside(
  row: { left: number; right: number; top: number }, box: { w: number; h: number }, win: { w: number; h: number },
): { left: number; top: number }
```

A submenu goes right of its parent row, or left when there is no room.

### Used by

- `placeBox`: `MenuBox.tsx` and `timeline/add/AddBox.tsx`.
