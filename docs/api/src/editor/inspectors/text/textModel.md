# src/editor/inspectors/text/textModel.ts

The lists of the text page, and a text for the curve graph.

## ANCHOR_GRID

The nine places in reading order. `SpotGrid` lays them out three by three.

## ANIM_OPTIONS

The four ways to come and go. The timeline's menu offers the same list.

## SIZE_OPTIONS

The five sizes, also for the timeline's menu.

## slideIsPointless

Whether a slide has no direction at this place, which is only the middle.

## textGraphInput

```ts
export function textGraphInput(item: TextItem): GraphInput
```

How visible the text is over its time: up over `in_ms`, down over `out_ms`, one curve for both.
