# src/editor/timeline/add/Pulled.tsx

The small picture that follows the pointer while a card is dragged.

## Pulled

```tsx
export const Pulled = ({ carry, art }: { carry: Carry; art: (t: Thing) => ReactNode })
```

It is drawn in a portal on `.editor` so a panel cannot clip it.

### Used by

- `AddBox.tsx`, `panels/effects/EffectsPanel.tsx`, `panels/layout/LayoutPanel.tsx`.
