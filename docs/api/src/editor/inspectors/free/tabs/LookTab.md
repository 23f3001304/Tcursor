# src/editor/inspectors/free/tabs/LookTab.tsx

The second part of the page: style, texture, colour and depth.

## LookTab

```tsx
export function LookTab({ pics, saved, ...p }: FreeProps & { pics: Stills; saved: Saved }): JSX.Element
```

The style first, then the texture, the five sliders that matter most, the finishes, and folds for the rest.

### Behaviours

- `takes a ready style and a ready texture, and gives the texture back`
