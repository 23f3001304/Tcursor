# src/hud/preview/pictures/useLive.ts

What is going to be recorded, live in the card.

## Live

```ts
export interface Live { ref: RefObject<HTMLCanvasElement | null>; aspect: number | null }
```

`ref` goes on the canvas that is drawn into. `aspect` is the width by the height of what it shows, or `null` while it shows
nothing of this target.

## useLive

```ts
export function useLive(id: string | null, maxW: number): Live
```

Draws every picture of `watch` into the canvas. React only hears about the first picture and about a new shape, so thirty
pictures a second cost no renders. It rests while the window is hidden, and ends when the page goes, which is also when a
take starts.

### Used by

- `src/hud/home/HomePage.tsx`.
