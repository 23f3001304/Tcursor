# src/editor/timeline/model/lookBlock.ts

How an effect, a text or a graphic becomes a block.

## lookRamp

```ts
export function lookRamp(key: string, len: number): number
```

How far into an effect the playhead goes when it was added. A change-over is best seen in its middle.

## lookBlock

```ts
export function lookBlock(k: Look, all: readonly Look[]): Partial<Block>
```

The name, the icon and the ramps. A free text is named by its first line, and its ramps are the time it needs to come in and to leave. A change-over that is hidden by another one says "Covered by Melt", or "Partly covered by Melt".
