# src/editor/panels/effects/pages/Find.tsx

The search field of the Effects page.

## Find

```tsx
export const Find: ({ value, onChange, among }) => JSX.Element
```

Escape and the cross clear it. Keys stop here, so editor shortcuts do not also fire.

`among` is how many effects there are, which the empty field tells.
