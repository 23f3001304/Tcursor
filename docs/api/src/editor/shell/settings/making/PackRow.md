# src/editor/shell/settings/making/PackRow.tsx

What is fetched once: not there, on its way, half there, or ready.

## PackRow

```tsx
export function PackRow({ pack, tried }: { pack: MakePack; tried: (work: Promise<unknown>)
```

One row. Only its button, which names the size, fetches anything.
