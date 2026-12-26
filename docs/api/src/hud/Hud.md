# src/hud/Hud.tsx

The recorder window: one glass card while idle, one pill during a take. It holds the state and hands it out; the
card, its pages, the pill and the sheet under it are all controlled by it. The recording itself is
`useRecordingFlow`, the sources are `useSources`, the settings are `useHudSettings`, the place in the app (page or
sheet) is `useViews`, and the window's size is `useHudWindow`.

## Hud

```ts
export function Hud({ onEdit }: { onEdit?: (folder: string) => Promise<void> }): JSX.Element
```

### Props

- `onEdit` - opens a project folder in the editor. Called after a take is saved, and from the Recordings page. It
  is awaited, so `saving` stays true until the editor has taken over the window (see `flow/handOff.md`).

### Behavior

- The root is `.hud`. It sits under the same token selectors as `.editor` in `editor.css`, so the recorder and the
  editor share one palette, one type scale and one set of controls.
- Its inline style carries `SIZE_VARS` and the width and height from `hudSize`, the same numbers the window is
  given, so the card and the window cannot drift apart.
- `Backdrop` paints the light behind the glass from the default wallpaper (`lightOf(paper)`).
- `pillShown` follows `StateSwap`'s `onSettled`, not `recording`: the window starts to glide when the card has
  finished leaving.
- One line of trouble at a time: `flow.err`, then `change.err`, then a failed export, then a recording that would
  not open. While idle it is the `Note` on the card, during a take it is the warning mark in the pill.
- Choosing something in the sheet closes it first and switches after, so the pill is back before the switch ends.
- Close waits for `stopForClose`, so closing during a take saves it.

### Used by

- `src/App.tsx` - the `hud` view.
