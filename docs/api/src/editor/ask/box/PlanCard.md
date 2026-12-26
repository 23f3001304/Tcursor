# src/editor/ask/box/PlanCard.tsx

The list of changes the AI suggests, shown above the ask bar.

## PlanCard

```tsx
export function PlanCard({ plan }: { plan: Plan }): JSX.Element
```

The title is the AI's note, or "Here is what would change". Each row has a button that shows the change on screen (`plan.look`) and a switch that leaves it out (`plan.flip`). A skipped row is dimmed. Call it only while `plan.rows` is set.

### Used by

- `src/editor/ask/box/AskBox.tsx`.
