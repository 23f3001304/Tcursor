# src/editor/inspectors/parts/behind/Background.tsx

The control for the flat colour behind words.

## Background

```tsx
export function Background({ look, send }): JSX.Element | null
```

A colour or None, and with a colour how much of it shows. Without one the picture is seen. Nothing for a look that has no words and no ground.
