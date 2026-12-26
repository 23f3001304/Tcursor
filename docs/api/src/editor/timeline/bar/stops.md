# src/editor/timeline/bar/stops.ts

Where Previous and Next jump to.

## nextStop

```ts
export function nextStop(blocks: readonly Block[], dur: number, t: number, by: 1 | -1): number | null
```

Stops are the two ends of the video and each block's start. A trim end gives its inner edge. Captions are left out because there are too many to step through. A stop within 50ms of `t` is skipped.
