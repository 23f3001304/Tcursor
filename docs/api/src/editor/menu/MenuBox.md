# src/editor/menu/MenuBox.tsx

The right click menu: a search field, rows, and one level of submenu.

## MenuBox

```tsx
export function MenuBox({ at, spec, close }: { at: MenuPoint; spec: MenuSpec; close: () => void }): JSX.Element
```

- The field has focus from the start. Typing searches rows and submenu rows. With words and `spec.ask`, a last row "Ask for ..." sends them to the AI. A menu without a hint only shows the field once somebody types, so a short menu has no empty field on top.
- A submenu opens after a short pause. The pause is longer when one is already open, so moving the pointer across other rows toward the submenu does not swap it.
- Arrows move, Right opens a submenu (only with an empty field, so the text cursor still works), Left and Escape go back, Enter runs.
- A row runs once. The menu closes first, then the action runs.
- The box is measured and placed by `placeBox`, the submenu by `placeBeside`.

### Used by

- `src/editor/menu/MenuHost.tsx`.
