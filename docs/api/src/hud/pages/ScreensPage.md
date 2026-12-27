# src/hud/pages/ScreensPage.tsx

What to record: every screen and window with its real picture, two to a row, screens first.

## ScreensPage

```ts
export function ScreensPage({ targets, value, onRefresh, onPick }: {
  targets: DisplayInfo[]; value: string | null; onRefresh: () => void; onPick: (id: string) => void;
}): JSX.Element
```

- `onRefresh` runs once when the page opens, so a window opened a moment ago is there.
- The pictures come one after the other (`usePicture`). Those of screens are taken again every second. Those of windows
  are taken once, because every program has to draw its window for that. Until a picture arrives, and when a window
  gives none, `BlankScreen` stands in.
- A window with an unusual shape is shown whole, not cropped.

### Used by

- `src/hud/Hud.tsx`.
