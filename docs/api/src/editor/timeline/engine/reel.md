# src/editor/timeline/engine/reel.ts

The thumbnail images for the film track.

## Reel

```ts
export class Reel {
  constructor(onReady: () => void)
  load(urls: readonly string[]): void
  at(share: number): HTMLImageElement | null
  url(share: number): string
  get aspect(): number
}
```

`share` is a position from 0 to 1. `at` returns `null` until the picture has loaded. `onReady` wakes the engine as each arrives. The aspect is 16:9 until one has loaded.
