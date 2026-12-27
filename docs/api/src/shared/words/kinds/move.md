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
  room: number;
  tone: Hex | null;
  chance: number;
  slot: boolean;
}
```

How far a letter is from its place, in letter heights and degrees. `room` is how much of its place in the line it takes.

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

## MarkPart

```ts
export type MarkPart = "x" | "y" | "wide" | "high" | "turn" | "round" | "rim" | "part" | "alpha" | "tone";
```

What a formula of a shape can say.

## Mark

```ts
export type Mark = Record<MarkPart, Formula> & {
  shape: Shape;
  by: By;
  who: Who;
  tones: Hex[];
  front: boolean;
  holds: boolean;
  shadow: number;
};
```

A shape that belongs to a part of the text, such as a bubble, a caret or a tick. `front` draws it over the letters, `holds` shows its letters only inside it.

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
