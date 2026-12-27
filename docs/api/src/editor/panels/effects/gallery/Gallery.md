# src/editor/panels/effects/gallery/Gallery.tsx

A grid of cards to add things with.

## Card

```ts
export interface Card { key; name; title; art: ReactNode; run: () => void; sub?; on?: boolean; thing?: Thing }
```

`sub` is a second line under the name, `on` marks one that is on for the whole video, and `thing` makes the card one that can be dragged onto the timeline.

## Gallery

```tsx
export const Gallery: ({ label, cards, carry, small }) => JSX.Element
```

Two columns, or three with `small`. The second click of a double click is ignored, so one thing is not added twice. The browser skips drawing the cards that are out of sight (`content-visibility` in `panels/pages.css`).
