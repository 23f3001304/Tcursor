# src/hud/window/morph.ts

Glides the window from the size it has to another one.

## Span

```ts
export interface Span { at: number; size: number }
```

A stretch along one side: where it starts and how long it is.

## inside

```ts
export function inside(want: Span, area: Span): number
```

Where `want` has to start to lie within `area`. When it is too long, its start wins, so the head of the card stays reachable.

## keepHidden

```ts
export const keepHidden: () => Promise<void>
```

Says again that this window must not be in recordings (`setCapturable(false)`). Windows has been seen to forget it after a resize. A failure is left to the log in Rust.

## morphWindow

```ts
export async function morphWindow(toW: number, toH: number, ms: number): Promise<void>
```

- It starts from the size and place the window really has, so it is right even in the middle of another glide. A newer
  call ends an older one.
- The middle of the top edge stays put, so the pill appears where the card was. If the end would leave the monitor's
  free area, for example the card coming back from a pill at the bottom of the screen, it moves just enough to fit.
- Reduced motion, or `ms` of 0, goes straight to the end.

### Used by

- `src/hud/window/useHudWindow.ts`.
