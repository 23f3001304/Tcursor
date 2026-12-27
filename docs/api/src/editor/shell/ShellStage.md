# src/editor/shell/ShellStage.tsx

The picture area of the editor: the `Stage` and the undo toast over it.

## ShellStage

```tsx
export function ShellStage({ p }: { p: ShellProps }): JSX.Element
```

It reads the time from the time store and passes `Stage` its props from `p`.

- Regions that sit on the edited timeline (layout, camera moves, zooms, effects, looks, captions, texts) come from `p.outDoc`. Clips, motion easing and the settings come from `p.doc`, because the time map already contains the clips.
- A press on the picture picks what is under it, and lets go when there is nothing. A press on the camera also opens the Camera section.
- A double click on a picked free text goes to its words (`onWords`).
- A right click does the same and then opens `pictureMenu`.

### Used by

- `EditorShell.tsx`.
