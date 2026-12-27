# src/hud/parts/RedGlide.tsx

The red button on its way from Record to Stop, so the eye keeps the thing that was clicked.

## useRedGlide

```ts
export function useRedGlide(phase: Phase, glass: MotionValue<number>): boolean
```

Whether the button is on its way. It leaves when a take starts, and comes back when a start failed. It has arrived when the
glass has. After a take there is nothing to come back from, because the pill that says Saving has no red button.

## RedGlide

```ts
export function RedGlide({ glass }: { glass: MotionValue<number> }): JSX.Element
```

One red shape on the lower right corner of the glass. Its place, size, corners and the white mark in it all follow the
height of the glass, from the round Stop at `PILL_H` to the wide Record at `CARD_H`, so it cannot arrive earlier or later
than the glass. While it is there, `hud.css` hides the two real buttons (`.hud.red-glides`).

### Used by

- `src/hud/Hud.tsx`.
