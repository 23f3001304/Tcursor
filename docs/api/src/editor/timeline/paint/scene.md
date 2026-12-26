# src/editor/timeline/paint/scene.ts

Draws one whole frame of the timeline.

## paintScene

```ts
export function paintScene(line: Engine, now: number, dpr: number): void
```

The order is the layering: beds, film, sound, blocks (picked ones last), previews, carried clip, selection box. The ruler, guide lines and playhead are drawn after, outside the clip, so scrolled tracks never cover them.
