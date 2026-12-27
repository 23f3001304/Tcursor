# src/editor/inspectors/look/LookInspector.tsx

The page of a picked effect.

## LookPageProps

```ts
export interface LookPageProps extends ItemProps {
  look: Look; looks: readonly Look[]; edits: LookEdits; thumbs: readonly string[]; dur: number;
  now: () => number; mid: () => Rect4; onSeek: (ms: number) => void; onRemove: () => void;
}
```

`now` is the playhead, and `mid` a box in the middle of what is in view.

## swapsFor

```ts
export const swapsFor = (key: string): LookEntry[]
```

The effects it can be swapped for: the same tab and the same place in the picture, so what stands around it in the video keeps working. A graphic is never among them, because it is more than its name.

## LookInspector

```tsx
export function LookInspector(p: LookPageProps): JSX.Element
```

For an effect of the catalogue; one that somebody made has `MadeInspector`. From the top: what it does, a note when another change-over covers it (`fields/CoverNote.md`), its words, how those words stand (`stand/StandFields.md`), the strength, its settings, where it goes, the moments it shows, on for the whole video or its times, and swap, reset and remove.

- Only settings that do something now are there (`settingsShown`). There is no strength for a `steady` effect, and no whole video for a change-over.
- With several of the same effect picked, a change reaches all of them. What belongs to one alone is hidden: place, moments, whole video and times.
- An effect from a newer version says so and can only be removed.

### Behaviours

`LookInspector.test.tsx`.
