# src/editor/shell/top/videoShape.ts

The words for the video's aspect ratio.

## shapeName

```ts
export const shapeName: (a: Aspect) => string
```

The ratio, or "Original" for the recording's own shape.

## shapeItems

```ts
export const shapeItems: (now: Aspect, set: (a: Aspect) => void) => MenuItem[]
```

The menu of shapes with the current one marked.
