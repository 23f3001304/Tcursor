# src/shared/art/read/words.ts

The texts of a drawing as a person reads and writes them.

## MAX_TEXT

```ts
export const MAX_TEXT = 400
```

The longest text the engine takes.

## Said

```ts
export interface Said { shown: string; from: string | null }
```

What is read, and where a number that counts up begins.

## readText

```ts
export function readText(text: string): Said
```

"{0>12.5}x" is shown as "12.5x", because the number that it counts to is what a person reads.

## hasNumber

```ts
export const hasNumber = (shown: string): boolean
```

Something that could count up.

## writeText

```ts
export const writeText = ({ shown, from }: Said): string
```

The way back. The first number counts up, and a text without one is kept as it is.

## fromTable

```ts
export const fromTable = (text: string): boolean
```

The text comes from a row of a table or from a formula.

## ownWords

```ts
export const ownWords = (art: Art): Part[]
```

The parts whose text is written in the drawing itself.

### Behaviours

- `show the number that is counted to, and keep where it began`
- `are only those that are written in the drawing itself`
