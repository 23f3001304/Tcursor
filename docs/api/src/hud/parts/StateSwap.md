# src/hud/parts/StateSwap.tsx

The change between the card and the take pill.

## StateSwap

```ts
export function StateSwap({ take, idle, pill }: { take: boolean; idle: ReactNode; pill: ReactNode }): JSX.Element
```

Both lie on each other in the same glass. The one that leaves fades out in 130 ms, the other one begins 100 ms after the
change, so the glass is never empty for long. Nothing is blurred or scaled: the glass itself moves (`window/morph.md`),
and the red button crosses over on its own (`RedGlide.md`).

### Used by

- `src/hud/Hud.tsx`.
