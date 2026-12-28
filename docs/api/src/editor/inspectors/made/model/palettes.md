# src/editor/inspectors/made/model/palettes.ts

Ready colours for effects with two or more.

## Palette

```ts
export interface Palette { name: string; tones: readonly string[] }
```

A run of colours from dark to light.

## PALETTES

The ten that are offered.

## inPlaces

```ts
export function inPlaces(palette: Palette, tones: readonly string[]): string[]
```

The palette in the places of an effect: its darkest colour goes where the darkest was, so paper stays lighter than ink.

## isPalette

```ts
export const isPalette = (palette: Palette, tones: readonly string[]): boolean
```

Whether the effect has these colours now.
