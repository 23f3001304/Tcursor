# src/editor/timeline/menus/swapMask.tsx

The row that turns a blur into pixelate and back.

## swapMask

```tsx
export function swapMask(p: ShellProps, e: EffectRegion, now: "blur" | "pixelate"): MenuRow
```

An effect's kind cannot be edited, so it adds the other kind, copies the box, strength, shape and fades, and removes the old one. The pick stays on the same source (stage, line or list).
