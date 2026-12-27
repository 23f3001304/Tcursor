# src/editor/inspectors/free/motion/StepCard.tsx

One step of a movement as a card.

## StepCard

```tsx
export function StepCard({
  w,
  send,
  it,
  part,
  len,
  open,
  onOpen,
}: FreeProps & { it: StepAt; part: Part; len: number; open: boolean; onOpen: () => void }): JSX.Element
```

Closed it says what happens and when. Open it has the changes of the letters, the time, by what it moves, the order, the feel and which letters it is for. The first step of an entrance changes where the text comes from.

### Behaviours

- `opens a step, changes it and takes it out`

### Used by

`MotionTab`
