# src/shared/words/kinds/look.ts

The parts of a free text that say how it looks, with every value there.

## Face

```ts
export interface Face {
  font: string;
  weight: number;
  width: number;
  slant: number;
  round: number;
  size: number;
  space: number;
  leap: number;
  case: Case;
  side: Side;
  fill: boolean;
  block: boolean;
  steady: boolean;
}
```

The letters. `width`, `slant` and `round` only work for `rounded`. `block` widens the letters of short lines, `steady` keeps a line as long as it is while its letters grow.

## Finish

```ts
export interface Finish {
  look: Kind;
  much: number;
  when: When;
}
```

## Stuff

```ts
export interface Stuff {
  look: string;
  tone: Formula;
  red: Formula;
  green: Formula;
  blue: Formula;
  light: Formula;
  high: Formula;
  cover: Formula;
  over: Over;
  scale: number;
  speed: number;
  bevel: number;
  gloss: number;
  metal: number;
}
```

The surface: a texture, formulas and how light falls on it.

## Ink

```ts
export interface Ink {
  tones: Hex[];
  angle: number;
  over: Over;
  flow: number;
  rim: number;
  rim_tone: Hex | null;
  hollow: boolean;
  shadow: number;
  glow: number;
  glow_tone: Hex | null;
  deep: number;
  deep_tone: Hex | null;
  shine: number;
  finish: Finish[];
  stuff: Stuff;
}
```

`angle` is the direction of the colours, `flow` how fast they move.

## Accent

```ts
export interface Accent {
  tones: Hex[];
  font: string | null;
  weight: number | null;
  width: number | null;
  slant: number | null;
  hollow: boolean | null;
  size: number;
  stuff: Stuff | null;
}
```

How the words between stars differ. `null` is as the rest.

## Back

```ts
export interface Back {
  kind: Plate;
  tone: Hex;
  alpha: number;
  round: number;
  pad: number;
}
```

## Spot

```ts
export interface Spot {
  at: [number, number];
  wide: number;
  turn: number;
  lean: [number, number];
  path: Path;
  bend: number;
  hold: Hold;
}
```

`at` is the middle of the text in parts of the picture or the window. `lean` is over its top, then around its side.

## Behind

```ts
export interface Behind {
  dark: number;
  soft: number;
  back: number;
  tone: Hex | null;
}
```

What happens to the picture behind the words. `tone` is a flat ground of that colour over the whole picture.
