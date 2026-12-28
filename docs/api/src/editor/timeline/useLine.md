# src/editor/timeline/useLine.ts

Creates the timeline engine and keeps it fed from React.

## useLook

```ts
export const useLook = (line: Engine | null): Look
```

Follows the engine's `Looks` store.

## useLine

```ts
export function useLine(p: ShellProps, blocks: readonly Block[], draw: (line: Engine) => void):
  { canvas: RefObject<HTMLCanvasElement>; line: Engine | null; off: Set<TrackId> }
```

The engine is made once. Its events go through a ref, so they always use the latest props. It is also put in `p.line` so keys and other panels can reach it. A hint for a block that is there already goes in without a name (`overBlocks`), and one without an end ends with the video. A double click on a text, a free text or a caption goes to its words. `off` is the muted sound tracks, tracks on which all added sounds are muted, and hidden captions.

### Used by

- `Timeline.tsx`.
