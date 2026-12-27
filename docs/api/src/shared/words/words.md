# src/shared/words/words.ts

The usual values and the limits of a free text, the same as in the engine.

## FREE_TEXT

```ts
export const FREE_TEXT = "free-text"
```

The key of the look that holds a free text.

## MAX_CHARS

```ts
export const MAX_CHARS = 300
```

## MAX_STEPS

```ts
export const MAX_STEPS = 12
```

## MAX_WAVES

```ts
export const MAX_WAVES = 6
```

## MAX_FINISHES

```ts
export const MAX_FINISHES = 4
```

For the look and for the movement, each.

## MAX_PLAYS

```ts
export const MAX_PLAYS = 12
```

## MAX_MARKS

```ts
export const MAX_MARKS = 8
```

## MAX_ECHOES

```ts
export const MAX_ECHOES = 8
```

## MAX_TONES

```ts
export const MAX_TONES = 4
```

## MAX_FORMULA

```ts
export const MAX_FORMULA = 600
```

Letters in one formula.

## FINISH

```ts
export const FINISH: Finish
```

## STUFF

```ts
export const STUFF: Stuff
```

A surface without a texture.

## PLAIN

```ts
export const PLAIN: WholeWords
```

A text with nothing changed.

## whole

```ts
export function whole(w: Words | undefined): WholeWords
```

Fills in what a project left out, down to each step, loop, shape and finish.

### Behaviours

- `knows the same keys as the engine`
- `fills in what a project left out`
- `fills in the parts that are formulas and copies`
- `explains every name once`
- `has recipes that point to each other`
