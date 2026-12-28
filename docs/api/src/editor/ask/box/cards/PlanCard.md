# src/editor/ask/box/cards/PlanCard.tsx

The plan the AI suggests, shown above the ask bar.

## PlanCard

```tsx
export function PlanCard({ plan }: { plan: Plan }): JSX.Element
```

The title is the AI's note, or "Here is what would change". Each row has a button that shows the change on screen (`plan.look`) and a switch that leaves it out (`plan.flip`). A skipped row is dimmed. The storyboard the plan was made from stands above the rows (`SketchCard.md`). Call it only while `plan.rows` is set.

## OfferActs

```tsx
export function OfferActs({ plan }: { plan: Plan }): JSX.Element
```

The bar while a plan is on offer: how many suggestions, **Discard**, and **Keep all**. The last one says **Keep** when there is one row or some are switched off, and cannot be pressed when all are.

### Used by

- `src/editor/ask/box/AskBox.tsx`.
