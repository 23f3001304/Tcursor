# src/editor/model/graphic.ts

What the editor needs to know about a graphic on the timeline.

## Graphic

```ts
export type Graphic = Look & { art: Art }
```

A look that shows a drawing.

## isGraphic

```ts
export const isGraphic = (k: Look | null | undefined): k is Graphic
```

## hasSize

```ts
export const hasSize = (k: Look): boolean
```

What stands on the picture as a whole gets larger, while an effect gets stronger.

## readStyle

```ts
export function readStyle(): string
```

The style new graphics are added in, kept on this computer.

## writeStyle

```ts
export function writeStyle(key: string): void
```

Remembers it.

## dressed

```ts
export const dressed = (t: Thing): Thing
```

A ready-made graphic in the style that was chosen last. An asset keeps its own look.
