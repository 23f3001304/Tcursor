# src/shared/art/read/parts.ts

The parts of a drawing as a person reads them: their order, their names, and numbers that move by themselves.

## Placed

```ts
export interface Placed { part: Part; depth: number; of: string | null; solid: boolean }
```

A part, how deep it lies in groups, the table its copies are made of (empty for copies without one), and whether it is a body in a stage.

## placedParts

```ts
export function placedParts(parts: readonly Part[], depth = 0, of: string | null = null, solid = false): Placed[]
```

Every part in every group and every stage, from the bottom one up.

## partOf

```ts
export const partOf = (art: Art, id: string): Part | undefined
```

One part by its id.

## KIND_NAME

```ts
export const KIND_NAME: Record<PartKind, string>
```

What each kind is called.

## plainName

```ts
export function plainName(id: string): string
```

An id as words: "n1-name" is "N1 name". A few short ids of the ready-made graphics have a name that says more.

## partName

```ts
export const partName = (p: Part): string
```

The name of a part, or its kind when it has no id.

## movesItself

```ts
export const movesItself = (n: Num | undefined): boolean
```

A formula or keys: the drawing changes this value by itself, so the page must not write over it unasked.

## plainSum

```ts
export function plainSum(formula: string, n: number): number | null
```

What a formula of numbers and `n` comes to. One that needs a time or a row has no single value and gives `null`.

## restOf

```ts
export function restOf(num: Num | undefined, usual: number, n = 1): number
```

Where a value rests: the number, the last key, or what the formula comes to. It is where setting it by hand begins.

### Behaviours

- `are found in every group, with the table that makes their copies`
- `have names that a person can read`
- `say which of their numbers move by themselves`
- `know where such a number rests, as a place to begin`
