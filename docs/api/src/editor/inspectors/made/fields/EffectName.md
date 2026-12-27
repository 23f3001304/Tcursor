# src/editor/inspectors/made/fields/EffectName.tsx

The name of an effect, which can be written over where it stands.

## EffectName

```tsx
export function EffectName({ name, onName }: { name: string; onName: (name: string) => unknown }): JSX.Element
```

Looks like the text around it until it is pressed. Kept with Enter or when it is left, put back with Escape or when it is empty.

### Behaviours

- `lets an effect of your own be renamed right in the title`
