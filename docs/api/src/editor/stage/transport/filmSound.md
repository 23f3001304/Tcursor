# src/editor/stage/transport/filmSound.ts

Keeps the added sounds beside the picture while the film runs.

## follow

```ts
export function follow(el: HTMLMediaElement, outMs: number): void
```

Under 60 ms nobody hears a difference and nothing is done. Up to 0.3 s the pace is bent by half a percent until it fits, which is not heard either. More than that is a jump.

`filmSound.test.ts` holds the three cases.
