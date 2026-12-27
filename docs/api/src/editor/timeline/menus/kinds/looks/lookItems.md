# src/editor/timeline/menus/kinds/looks/lookItems.tsx

The menu rows of picked effects.

## lookItems

```tsx
export function lookItems(p: ShellProps, look: Look, hits: Picked["hits"]): MenuItem[]
```

Edit the words, Swap for, Strength, Whole video and Reset. Rows an effect has no use for are left out, and Reset is off while nothing was changed. One that somebody made has Start from another in place of Swap for. A free text has rows of its own, from `freeItems`, and a graphic from `graphicItems`.

### Behaviours

- `of an effect of your own says its name, and only has a strength when it uses one`
