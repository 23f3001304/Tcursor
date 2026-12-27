# src/editor/inspectors/free/motion/card/Card.tsx

The card a step and a loop share. The parts and sliders of an effect use it too.

## Card

```tsx
export function Card({
  name,
  says,
  span,
  open,
  onOpen,
  onDrop,
  children,
}: {
  name: string;
  says: string;
  span?: readonly [from: number, to: number];
  open: boolean;
  onOpen: () => void;
  onDrop?: () => void;
  children: ReactNode;
}): JSX.Element
```

`span` is drawn as a thin line at the foot, over the whole length of the text. Without `onDrop` it cannot be removed.
