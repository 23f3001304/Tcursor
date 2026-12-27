# src/editor/panels/graphics/GraphicsPanel.tsx

The Graphics page of the left sidebar.

## GraphicsPanel

```tsx
export function GraphicsPanel({ p }: { p: ShellProps }): JSX.Element
```

One long page like the Effects page: what the user brought, the style in which new graphics are added, then numbers, charts, diagrams, figures and 3D. A press adds one at the playhead, and every card can be dragged onto the timeline. One with words of its own goes to its text field afterwards.

### Behaviours

- `shows every ready-made one on one page, by group, each with its use`
- `adds one in the style that was chosen last, and remembers that style`
- `finds ready-made ones and the user's own by name`
- `says what can be added while there is nothing`
