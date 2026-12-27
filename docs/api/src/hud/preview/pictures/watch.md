# src/hud/preview/pictures/watch.ts

Fetches the pictures of a live look at a screen or a window.

## watch

```ts
export function watch(
  target: string, maxW: number, show: (jpeg: Blob | null) => Promise<void> | void,
): () => void
```

- Opens a look (`lookOpen`) and asks for one picture after the other. The next one is only asked for when `show` is done
  with the last, so a slow page gets fewer pictures and never old ones.
- When the target is gone, `show` gets `null`, and the target is looked for again every 2 seconds.
- Looks are numbered by the clock, always higher than the one before, also after a reload of the page. The highest
  number wins in Rust, so a late answer to an older look cannot take the place of a newer one.
- The function it returns ends the look.

Tests: `watch.test.ts`.

### Used by

- `src/hud/preview/pictures/useLive.ts`.
