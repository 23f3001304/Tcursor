# src/editor/timeline/engine/state.ts

The engine's input, its events, and the small summary React reads back.

## EngineState

```ts
export interface EngineState {
  blocks; hints; picks; off; has; mic; system; waves; gain; clicks; thumbs; dur; playing; snap; tones;
}
```

All that drawing needs. `hints` are suggested blocks not yet kept. `off` are muted or hidden tracks. `waves` are those of the added sounds, by their id.

## EngineEvents

```ts
export interface EngineEvents { seek; pick; change; order; addZoom; open; menu; draw }
```

How the canvas tells the editor what the person did. `change` returns the new blocks. `draw` runs after each frame.

## Look

```ts
export interface Look { share: number; whole: boolean; moving: boolean; carrying: TrackId | null }
```

## Looks

```ts
export class Looks {
  now: Look
  subscribe(fn: () => void): () => void
  tell(next: Look): void
  clear(): void
}
```

A store for `Look`. `share` is rounded and listeners run only on a change, so React does not render on every frame.

## EMPTY

```ts
export const EMPTY: EngineState
```

The state before React has fed the engine.
