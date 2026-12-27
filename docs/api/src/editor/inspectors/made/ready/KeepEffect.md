# src/editor/inspectors/made/ready/KeepEffect.tsx

The button that keeps an effect for every video.

## OwnEffects

```tsx
export interface OwnEffects { all: readonly OwnEffect[]; write: (change: (s: Settings) => Settings) => void }
```

## KeepEffect

```tsx
export function KeepEffect({ look, own }: { look: Look; own: OwnEffects }): JSX.Element
```

Asks for the name in place, and then says where the effect is.

### Behaviours

- `is kept for every video, under a name of its own`
