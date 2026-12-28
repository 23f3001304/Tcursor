# src/editor/timeline/model/speech.ts

Laying what was said on the timeline.

## PAUSE_MS

```ts
export const PAUSE_MS = 500;
```

Between two paragraphs.

## speechOp

```ts
export function speechOp(said: readonly Speech[], at: number, blocks: readonly Block[], map: TimeMap): EditOp | null
```

One block after another, from a moment on or after what is being said there. The pauses are those of the finished film, so cuts do not count.
