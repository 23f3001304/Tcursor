# src/editor/inspectors/look/fields/Moments.tsx

The moments of the recording an effect shows side by side.

## thumbAt

```ts
export function thumbAt(thumbs: readonly string[], ms: number, dur: number): string | undefined
```

The film strip picture nearest to a moment, so no new pictures have to be made.

## Moments

```tsx
export function Moments({ stills, thumbs, dur, now, onSeek, onChange }): JSX.Element
```

Up to four. The plus adds the moment under the playhead, a press on a picture goes to it. With none the engine chooses them.
