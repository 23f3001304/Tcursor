# src/editor/panels/cursor/CursorPanel.tsx

The Cursor page: the cursor's style, look, size and movement, and what a click does.

## STYLES

```ts
const STYLES: { value: CursorStyle; label: string; title: string }[]
```

Original (`system`), Enhanced and Hidden.

## FEEL_OPTIONS

```ts
const FEEL_OPTIONS: { value: Feel; label: string; title: string }[]
```

Natural, Smooth and Cinematic. Each sets several movement values at once (`FEELS` in `cursorFeel.ts`).

## pct

```ts
const pct = (v: number) => string
```

A percent label.

## CursorPanel

```tsx
export function CursorPanel({ settings, clicks, wallpaper, onChange, onClicks, clickLook, recordedWithoutCursor }): JSX.Element
```

- `settings` / `onChange` - the video's `CursorSettings`, passed back whole.
- `clicks` / `onClicks` - the video's `ClickFxSettings`.
- `clickLook` - the row for click effects of the catalogue (`effects/pages/LookRows.tsx`), under "When you click".
- `wallpaper` - the background behind the try-out box (`TryCursor`).
- `recordedWithoutCursor` - with style Original, adds a note that the cursor is drawn again from the path, because the recording has none in the picture.

From top to bottom: the try-out box and the style; for Enhanced only, the pack shelf, Size and Movement; then "When you click" (`ClickShelf`). The rest is behind one `Disclosure`: key captions, click tuning and the held effect, and for Enhanced the click bounce, smoothness, straighter path, trail, lean, glass backing and your own cursor folders. Reset restores `DEFAULT_CURSOR_SETTINGS` and leaves the click settings alone.

Movement shows no choice when the values match none of the three feels.

Tests: `CursorPanel.test.ts`.
