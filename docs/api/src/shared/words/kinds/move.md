# src/shared/words/kinds/move.ts

The parts of a free text that move it.

## Pose

```ts
export interface Pose {
  x: number;
  y: number;
  z: number;
  turn: number;
  flip: number;
  spin: number;
  size: number;
  wide: number;
  tall: number;
  slant: number;
  alpha: number;
  blur: number;
  bold: number;
  weight: number;
  width: number;
  apart: number;
  dust: number;
  wrong: number;
  tone: Hex | null;
  chance: number;
  slot: boolean;
}
```

How far a letter is from its place, in letter heights and degrees.

## Step

```ts
export interface Step {
  at: number;
  end: boolean;
  secs: number;
  spread: number;
  to: Partial<Pose>;
  by: By;
  order: Order;
  ease: Ease;
  who: Who;
  around: Around;
}
```

One movement. With `end` its time is counted back from the end of the text.

## Wave

```ts
export interface Wave {
  what: What;
  much: number;
  secs: number;
  lag: number;
  shape: WaveShape;
  by: By;
  who: Who;
  around: Around;
}
```

A movement that repeats.

## PlayPart

```ts
export type PlayPart = What | "dust" | "wrong";
```

## Play

```ts
export type Play = Record<PlayPart, Formula> & {
  by: By;
  who: Who;
  around: Around;
  slot: boolean;
};
```

A set of formulas that move the letters.

## Warp

```ts
export interface Warp {
  x: Formula;
  y: Formula;
}
```

Formulas that bend the finished text.

## Air

```ts
export interface Air {
  tones: Hex[];
  tone: Formula;
  much: Formula;
  light: boolean;
  front: boolean;
}
```

Formulas that draw something over the whole picture.

## Echo

```ts
export interface Echo {
  many: number;
  x: number;
  y: number;
  z: number;
  lag: number;
  fade: number;
  both: boolean;
  hollow: boolean;
}
```

Copies behind the text.
