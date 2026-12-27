# src/editor/timeline/model/graphicThings.ts

Graphics as things that can be added.

## graphicThing

```ts
export const graphicThing = (g: ReadyGraphic): Thing
```

A ready-made one, as long as it naturally is.

## ASSET_KIND

```ts
export const ASSET_KIND: Record<Asset["kind"], string>
```

What each kind of asset is called.

## assetThing

```ts
export const assetThing = (a: Asset): Thing
```

One the user brought. `pic` is its small picture, if its file shows one.

## GRAPHIC_THINGS

```ts
export const GRAPHIC_THINGS: readonly Thing[]
```

All ready-made ones.
