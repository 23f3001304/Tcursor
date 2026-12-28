# src/shared/made/names.ts

The names and functions a formula of an effect can use, with a word on each, for the help list. A test reads the Rust files, so nothing can be missing.

## NameGroup

```ts
export interface NameGroup { name: string; names: readonly Said[] }
```

`Said` is a name and what it is.

## PIXEL_NAMES

```ts
export const PIXEL_NAMES: readonly NameGroup[]
```

## SHEET_NAMES

```ts
export const SHEET_NAMES: readonly NameGroup[]
```

## WORD_NAMES

```ts
export const WORD_NAMES: NameGroup
```

Only for an effect that has a word.

## MADE_FUNCTIONS

```ts
export const MADE_FUNCTIONS: readonly string[]
```

Those of the free text and a few more for coming and going.

## LOOKING

```ts
export const LOOKING: readonly string[]
```

Functions that look at another point of the picture, or at the letters around a point.

### Behaviours

- `names everything the engine knows, and nothing else`
- `lists every function, with one name for those that have two`
