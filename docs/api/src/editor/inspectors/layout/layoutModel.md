# src/editor/inspectors/layout/layoutModel.ts

The decisions of the layout page.

## layoutGraphInput

The layout for the curve graph, with the nearest one on each side.

## LAYOUT_PRESETS

The four layouts that can be picked. `screen` is not one of them: it is what the video shows where there is no layout. The timeline's menu offers the same list.

## boxesFor

```ts
export const boxesFor = (layout, presets: LayoutPresets | null) => ArrThumb
```

The boxes of a layout's picture, from the real places the core reports for this project. Until those have arrived it is a drawing.

## pickedLayout

```ts
export function pickedLayout(seg: LayoutSeg, presets: LayoutPresets | null): string | null
```

The card to light. A layout that was arranged by hand has none, unless the arrangement is the layout's own, which older versions stored on every pick.

## layoutOps

The two ops of a pick: the layout, then clearing the arrangement.
