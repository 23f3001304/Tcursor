# src/editor/controls/fields/Cards.tsx

A grid of picture cards where exactly one can be picked.

## CardOption

```ts
export interface CardOption<T extends string> { value: T; label: string; art: ReactNode; title?: string; grip?: Pick<DOMAttributes<HTMLElement>, ...> }
```

One card. `grip` holds pointer handlers for a card that can also be dragged, such as onto the timeline.

## Cards

```tsx
export function Cards<T extends string>({ label, options, value, onChange, cols = 3, bare = false, ring, tail }): JSX.Element
```

- A `radiogroup`. Only the picked card takes Tab (the first one when nothing is picked). Arrow keys move the pick, using the same rule as `Segmented`.
- `value: null` lights no card. Callers use it when the current setting matches none of them.
- `bare` hides the names. The name then becomes the accessible name and the tooltip.
- The ring slides from card to card. Grids that share one `ring` id slide it between each other.
- `tail` is extra content at the end of the grid, such as a "your own" card.

### Used by

- `Shelf`, `inspectors/layout/LayoutCards.tsx`, and pages that import it through `Controls`.
