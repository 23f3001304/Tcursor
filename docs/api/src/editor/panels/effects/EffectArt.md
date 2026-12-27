# src/editor/panels/effects/EffectArt.tsx

The small pictures for the time effects.

## TimeThing

```ts
export type TimeThing = "speed" | "cut" | "quiet";
```

## TimeArt

```tsx
export const TimeArt: ({ of }: { of: TimeThing }) => JSX.Element
```

The art is drawn by CSS. Only speed has a word on it ("2x").
