# src/editor/inspectors/free/motion/WaveCard.tsx

One loop as a card.

## WaveCard

```tsx
export function WaveCard({
  w,
  send,
  at,
  open,
  onOpen,
}: FreeProps & { at: number; open: boolean; onOpen: () => void }): JSX.Element
```

What moves, how, how far, how often, and how much later each letter begins. Another kind of movement brings a distance that fits it.

### Used by

`MotionTab`
