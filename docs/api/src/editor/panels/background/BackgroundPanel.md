# src/editor/panels/background/BackgroundPanel.tsx

The Background page: what is behind the window, the window's frame, and how bright each layer is.

## BackgroundPanel

```tsx
export function BackgroundPanel({ folder, doc, wallpaper, waves, webcam, onSaveSettings }: {
  folder: string; doc: EditDoc; wallpaper: string; waves?: ReactNode; webcam?: boolean;
  onSaveSettings: (next: EditDoc["settings"]) => void;
}): JSX.Element
```

From the top: the backgrounds (`Papers.md`) with the switch for the living waves, four frames to pick from, the brightness of each layer (`Brightness.md`), and a fold with the numbers: padding, corners and blur.

- Everything is saved as part of `doc.settings`, one step in the history for each change.
- There is no blur for a moving background: it is worked out once for a still picture, so on a video it would do nothing.
- "Reset background" puts background, frame and brightness of the background back and keeps the user's own picture.

### Behaviours

- `starts with eight that differ, and shows every one in its group when asked`
- `keeps the chosen one in sight even when it is not among the first eight`
- `changes only the wallpaper`
- `opens on Colour when the background is one, and saves the one picked`
- `sets the space around the picture and its corners in one step`
- `belongs to every layer by itself, and the background's can go both ways`
- `has no webcam to change when there is none`
- `resets the whole page but keeps your own picture`
