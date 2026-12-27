# src/shared/art/read/tones.ts

The colours of a drawing by their names.

## styleOf

```ts
export const styleOf = (key: string | undefined): GraphicStyle
```

The style, or the usual one.

## NamedTone

```ts
export interface NamedTone { key: string; label: string }
```

A colour and what the page calls it.

## FIRST_TONES

```ts
export const FIRST_TONES
```

The four that show most.

## MORE_TONES

```ts
export const MORE_TONES
```

The rest: texts, grounds, lines, good and bad.

## ownTones

```ts
export const ownTones = (art: Art): NamedTone[]
```

Colours that only this drawing knows, such as the skin of a figure.

## hexOf

```ts
export function hexOf(art: Pick<Art, "style" | "tones">, tone: string, deep = 0): string | null
```

The colour a name stands for. What it is mixed with is left out, so it is only for showing which colour it is.

## fillTone

```ts
export const fillTone = (fill: Fill | undefined): string | null
```

The name of a fill, or of the first of several colours.

## hasOwnTones

```ts
export const hasOwnTones = (art: Art): boolean
```

Something of the style was changed: its letters or one of its colours.

## plainTones

```ts
export function plainTones(art: Art): ArtChange
```

Back to what the style brings. A colour that only this drawing knows stays, because its parts use the name.

### Behaviours

- `come from its style until it has one of its own`
- `go back to the style without losing the names that only this drawing knows`
