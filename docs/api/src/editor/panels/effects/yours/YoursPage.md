# src/editor/panels/effects/yours/YoursPage.tsx

The shelf Yours of the Effects page.

## YoursPage

```tsx
export function YoursPage({ p, own, write, pics, carry, onAdd }): JSX.Element
```

The card to make one, and the effects that were kept. A press adds one, it can be dragged onto the timeline like every card, and its menu renames or deletes it.

### Behaviours

- `adds a kept one just as it was kept`
- `renames and deletes one`
- `are found by what they are called`
