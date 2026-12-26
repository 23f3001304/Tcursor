# src/editor/timeline/Timeline.tsx

The bottom half of the editor: the timeline's tools, the track names and the canvas the tracks are drawn on. The drawing and pointer work live in `engine/`, driven through `useLine`.

## Grip

```ts
export interface Grip { onPointerDown: (e: PointerEvent<HTMLElement>) => void; onDoubleClick: () => void }
```

The handlers for the top edge that drags the timeline's height. The shell owns the height and passes them in.

## Timeline

```tsx
export function Timeline({ p, grip }: { p: ShellProps; grip: Grip })
```

- Blocks come from `blocksOf(doc, dur)`. `tracksFor` picks the rows from the blocks, the sound files, whether there is a webcam, and what is being carried.
- `placeParts` moves the DOM parts (names, empty-row hints, peek, tip, menus) to match each canvas draw, without a React render.
- `Quick`, the small bar over a picked block, shows only when the pick was made on the timeline, the view is not moving and nothing is playing.
- The line is woken after every render.
