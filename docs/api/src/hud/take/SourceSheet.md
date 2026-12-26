# src/hud/take/SourceSheet.tsx

The sheet under the pill: change the screen, camera or microphone during a take.

## SourceSheet

```ts
export function SourceSheet({ view, onView, targets, screenId, onScreen, camera, camNote, mic, micNote }: {
  view: SourceView; onView: (view: SourceView) => void;
  targets: DisplayInfo[]; screenId: string | null; onScreen: (id: string) => void;
  camera: RowMenu | undefined; camNote: string; mic: RowMenu | undefined; micNote: string;
}): JSX.Element
```

- `view` is the three rows, or the list of one of them inside the same sheet. The window is too short for a menu to
  hang out of it, so the list takes the sheet's place, with Back over it.
- The same rows as the card, without switches: a source cannot be added to a take that started without it.
- A source with nothing to choose from cannot be opened.

### Used by

- `src/hud/Hud.tsx`.
