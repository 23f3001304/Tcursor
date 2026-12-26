# src/editor/shell/side/Slab.tsx

The one glass shape behind the sidebar, with a tab that moves to the current section.

## Slab

```tsx
export function Slab({ railWidth }: { railWidth: number }): JSX.Element
```

Each frame it finds the current rail button and draws `slabPath`. The leading edge uses a stiffer spring than the trailing one, so the tab stretches as it travels. The path is written straight to the element, and only when it changed. Under reduced motion it jumps.
