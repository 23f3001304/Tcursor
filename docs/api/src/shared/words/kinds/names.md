# src/shared/words/kinds/names.ts

The words a free text knows for its choices. They are the names in the project file.

## Case

```ts
export type Case = "typed" | "upper" | "lower";
```

## Side

```ts
export type Side = "left" | "middle" | "right";
```

## Over

```ts
export type Over = "all" | "line" | "word" | "letter";
```

What the colours or a texture run across.

## Plate

```ts
export type Plate = "none" | "all" | "line" | "word" | "accent" | "under" | "side";
```

What stands behind the words.

## Path

```ts
export type Path = "straight" | "arc" | "circle" | "wave";
```

## Hold

```ts
export type Hold = "picture" | "window";
```

Whether the text lies over the picture or on the window.

## Show

```ts
export type Show = "together" | "word" | "line";
```

## By

```ts
export type By = "letter" | "word" | "line" | "all";
```

What moves as one.

## Order

```ts
export type Order = "first" | "last" | "middle" | "edges" | "chance";
```

## Ease

```ts
export type Ease = "smooth" | "even" | "in" | "out" | "snap" | "over" | "spring" | "bounce" | "ticks";
```

## Who

```ts
export type Who = "all" | "accent" | "rest" | "odd" | "even" | number[] | string[];
```

A group, or the numbers of the words, counted from 0.

## Around

```ts
export type Around = "middle" | "top" | "bottom" | "left" | "right";
```

The point a letter turns and grows around.

## WaveShape

```ts
export type WaveShape = "sway" | "beat" | "hop" | "shake" | "drift" | "round";
```

## When

```ts
export type When = "always" | "coming" | "leaving" | "ends" | "bursts" | "turns";
```

## Kind

```ts
export type Kind =
  | "glow"
  | "liquid"
  | "glitch"
  | "split"
  | "ripple"
  | "rays"
  | "glass"
  | "dots"
  | "pixels"
  | "lines"
  | "long"
  | "picture";
```

The finishes.

## Shape

```ts
export type Shape =
  | "box"
  | "ring"
  | "line"
  | "corners"
  | "cross"
  | "tick"
  | "arrow"
  | "wave"
  | "scribble"
  | "hand";
```

What can be drawn with the words.

## What

```ts
export type What =
  | "x"
  | "y"
  | "z"
  | "turn"
  | "flip"
  | "spin"
  | "size"
  | "wide"
  | "tall"
  | "slant"
  | "alpha"
  | "blur"
  | "bold"
  | "weight"
  | "width"
  | "apart"
  | "room";
```

What a loop or a formula can move.

## Formula

```ts
export type Formula = string;
```

A formula as it is typed, empty when there is none.
