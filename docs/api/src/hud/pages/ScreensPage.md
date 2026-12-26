# src/hud/pages/ScreensPage.tsx

What to record: every screen and window with its real picture, two to a row, screens first.

## ScreensPage

```ts
export function ScreensPage({ targets, value, onRefresh, onPick }: {
  targets: DisplayInfo[]; value: string | null; onRefresh: () => void; onPick: (id: string) => void;
}): JSX.Element
```

- `onRefresh` runs once when the page opens, so a window opened a moment ago is there.
- Each picture is asked for once (`usePicture` with `live` false), one after the other. Until it arrives, and when a
  window gives none, `BlankScreen` stands in.
- A window with an unusual shape is shown whole, not cropped.

### Used by

- `src/hud/Hud.tsx`.
