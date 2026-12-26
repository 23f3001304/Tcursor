# src/editor/timeline/bar/ZoomControl.tsx

The timeline zoom slider and buttons.

## zoomLine

```ts
export function zoomLine(line: Engine | null, by: number): void
```

Multiplies the zoom, holding the playhead in place. Also used by the `+` and `-` keys.

## ZoomControl

```tsx
export function ZoomControl({ line, look }: { line: Engine | null; look: Look }): JSX.Element
```

The slider position is `look.share`: 0 is the whole recording, 1 is the closest zoom. **Show all** appears only when zoomed in. Arrow keys on the slider stop there so they do not move the playhead.
