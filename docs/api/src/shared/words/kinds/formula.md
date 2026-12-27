# src/shared/words/kinds/formula.ts

What can be written in a formula, in the words shown under its field.

## Said

```ts
export type Said = readonly [name: string, is: string];
```

## OF_STUFF

```ts
export const OF_STUFF: readonly Said[]
```

For the surface of the letters.

## OF_WARP

```ts
export const OF_WARP: readonly Said[]
```

For bending the text.

## OF_AIR

```ts
export const OF_AIR: readonly Said[]
```

For what is drawn around it.

## OF_PLAY

```ts
export const OF_PLAY: readonly Said[]
```

For moving letters.

## OF_MARK

```ts
export const OF_MARK: readonly Said[]
```

For the shapes that go with the words.

## FUNCTIONS

```ts
export const FUNCTIONS: readonly string[]
```

The same in every formula.

### Behaviours

- `explains every name once`
