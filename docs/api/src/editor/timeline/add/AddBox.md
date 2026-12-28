# src/editor/timeline/add/AddBox.tsx

The popup that lists everything that can be added to the video.

## AddBox

```tsx
export function AddBox({ p }: { p: ShellProps }): JSX.Element
```

Shows while `p.lineUi.adding` is set. Click or Enter adds at the chosen time, or at the playhead. A card can also be dragged onto the timeline (`useCarry`); the box fades while it is carried. Escape drops the carry and closes. Camera things show only with a webcam. A new text gets focus on its words.

With an empty field it shows the few usual things. Typing also finds all effects, ready-made ones, mixes, graphics, sounds, music and what the user brought, and the box keeps the height it opened with. "All effects" goes to the chosen time and opens the Effects page.

### Used by

- `src/editor/shell/EditorShell.tsx`.
