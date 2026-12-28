# src/editor/stage/fx/captionLit.ts

The colour of the spoken word, as in `src-tauri/src/export/fx/caption/lit.rs`. Both tests hold the same table.

## bright

The relative luminance of a colour, 0 to 1.

## contrast

The contrast of two colours, 1 to 21.

## blend

A colour with the share `k` of a grey `b` in it, in whole steps.

## litColor

```ts
export function litColor(style: CaptionStyle, accent: Rgb): Rgb
```

A picked colour stays as it is, and so does the accent without a box. On a box the accent gets lighter or darker until it can be read.
