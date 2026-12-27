# src/editor/timeline/paint/tones.ts

The canvas colours for the dark and light themes. The canvas cannot read CSS classes, so they are here.

## Tone

```ts
export interface Tone { top: string; low: string; ink: string; glow: string }
```

`glow` is bare RGB numbers so an alpha can be added.

## Tones

```ts
export interface Tones { block; zoomBase; bed; bedNew; lifted; shade; hover; edge; patch; wave; ruler; marquee; ghost; sweep; sweepBlend; point; head; headGlow; guide }
```

## DARK

```ts
export const DARK: Tones
```

## LIGHT

```ts
export const LIGHT: Tones
```

## toneFor

```ts
export const toneFor = (tones: Tones, kind: Coloured, mark?: Block["mark"]): Tone
```

The colour of a block. Graphics lie among the effects and have a colour of their own.
