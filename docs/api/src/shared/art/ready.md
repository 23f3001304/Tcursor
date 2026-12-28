# src/shared/art/ready.ts

The ready-made graphics and their styles, read from the files of the engine, so both sides know the same ones.

## GRAPHIC

```ts
export const GRAPHIC = "graphic"
```

The look that shows a drawing.

## ReadyGraphic

```ts
export interface ReadyGraphic { key; name; group; say; secs; art }
```

One ready-made graphic: its name, one line about its use, and how long it naturally is.

## GraphicStyle

```ts
export interface GraphicStyle { key; name; say; font; tones }
```

The letters and the colours of a style.

## GRAPHICS

```ts
export const GRAPHICS: readonly ReadyGraphic[]
```

All of them: numbers, charts, diagrams, figures, interface, film, essay and 3D.

## STYLES

```ts
export const STYLES: readonly GraphicStyle[]
```

The styles. The first is the usual one.

## GRAPHIC_GROUPS

```ts
export const GRAPHIC_GROUPS
```

The groups in the order of the Graphics page.

## graphicOf

```ts
export const graphicOf = (key: string): ReadyGraphic | undefined
```

One by its key.

## graphicStill

```ts
export const graphicStill = (key: string, style?: string | null): string
```

The name under which `look_stills` draws a picture of a ready-made one.

## assetStill

```ts
export const assetStill = (id: string): string
```

The same for something the user brought.
