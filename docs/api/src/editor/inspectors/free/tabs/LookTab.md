# src/editor/inspectors/free/tabs/LookTab.tsx

The second part of the page: style, texture, colour and depth.

## LookTab

```tsx
export function LookTab({ look, change, pics, saved, ...p }: FreeProps & { look: Look; change: Send; pics: Stills; saved: Saved }): JSX.Element
```

The style first, then the texture, the sliders that matter most (opacity and brightness among them), the finishes, and folds for the rest. "Behind the words" is in the open: the flat colour and how much of it shows, or, when it does not cover the picture, how dark and how soft the picture gets.

### Behaviours

- `takes a ready style and a ready texture, and gives the texture back`
