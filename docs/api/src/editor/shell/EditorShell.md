# src/editor/shell/EditorShell.tsx

The layout of the editor window: top bar, tool sidebar, picture, item panel and timeline.

## EditorShell

```tsx
export function EditorShell({ p, top, low, children }): JSX.Element
```

- `top` is the top bar. `low` draws the timeline and gets the grip for its height.
- The timeline's natural height is measured once, from the project as it was opened, so later edits do not move the split.
- In a narrow window an open item page shuts the tool page, leaving the rail. Picking a section then lets the item go.
- A camera section is shown as Background when there is no webcam (`shownSection`).
- It also mounts the menus, the Add box and the window's resize edges.
