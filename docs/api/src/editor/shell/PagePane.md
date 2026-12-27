# src/editor/shell/PagePane.tsx

The frame of a sidebar page: a heading and a scrolling body.

## PagePane

```tsx
export function PagePane({ id, title, icon, aside, drag, children }): JSX.Element
```

A new `id` scrolls to the top and brings the content in (`Rise`). `drag` makes the heading move the window. `title` is a text, or a field for an effect whose name can be written over.

### Used by

- `side/Sidebar.tsx` and `item/ItemPanel.tsx`.
