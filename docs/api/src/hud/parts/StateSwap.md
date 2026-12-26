# src/hud/parts/StateSwap.tsx

The change between the card and the take pill.

## StateSwap

```ts
export function StateSwap({ take, onSettled, idle, pill }: {
  take: boolean; onSettled: (take: boolean) => void; idle: ReactNode; pill: ReactNode;
}): JSX.Element
```

- The one that leaves frosts over (140ms), then the other clears out of the same frost on a spring.
- `onSettled` fires between the two, with the one about to show. `Hud` sizes the window from it, so the window glides
  while the new state arrives.
- The filter is taken off when the arrival ends. A filter left on would become the containing block of the fixed
  device menus and move them.

### Used by

- `src/hud/Hud.tsx`.
