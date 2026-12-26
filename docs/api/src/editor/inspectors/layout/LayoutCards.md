# src/editor/inspectors/layout/LayoutCards.tsx

The layout choices as small pictures.

## LayoutCards

```tsx
export function LayoutCards({ value, presets, onChange, onOwn, grip }): JSX.Element
```

One card per entry of `LAYOUT_PRESETS`, drawn from the project's own presets. With `onOwn` a last card, "By hand", starts arranging on the picture. `grip` makes a card draggable.

### Used by

- `panels/layout/LayoutPanel.tsx`, `LayoutInspector.tsx`, `hud/settings/tabs/LayoutTab.tsx`.
