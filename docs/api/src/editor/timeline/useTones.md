# src/editor/timeline/useTones.ts

The canvas colours for the current theme.

## tonesFor

```ts
export function tonesFor(theme: string | undefined, systemIsLight: boolean): Tones
```

Light for theme `light`, or `system` on a light system. Otherwise dark.

## useTones

```ts
export const useTones = (): Tones
```

Updates when the page's `data-theme` or the system colour scheme changes.
