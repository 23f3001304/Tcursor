# src/editor/shell/frameSize.ts

The sizes the user drags: the sidebar width and the timeline height.

## FrameSize

```ts
export interface FrameSize { side?: number; tracks?: number }
```

A missing value means the stylesheet's own size.

## clampSide

```ts
export const clampSide: (px: number, winW: number) => number
```

340 to 560 px, and at least 520 px of the window stays for the rest.

## clampTracks

```ts
export const clampTracks: (px: number, winH: number) => number
```

At least 140 px, and 466 px of the window stays above.

## readFrame

```ts
export function readFrame(): FrameSize
```

Reads `tcursor.editor.frame`. Anything unusable reads as unset.

## useFrameSize

```ts
export function useFrameSize(): { vars, sideGrip, tracksGrip }
```

`vars` are the CSS variables to set on the editor. While dragging, the variable is written straight to the element, so nothing redraws; the size is saved when the drag ends. A double click on a grip goes back to the default.
