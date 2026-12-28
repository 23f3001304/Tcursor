# src/editor/inspectors/made/formulas/model/keys.ts

The formulas a part can have, with the words the page uses for them.

## FORMULAS

```ts
export const FORMULAS = "made-formulas";
```

The id of the fold, so another page can open it.

## Key

```ts
export interface Key { key: FormulaKey; label: string; says: string; first: string }
```

`first` is a formula that leaves everything as it is, to begin with.

## PIXEL_KEYS

```ts
export const PIXEL_KEYS: readonly Key[]
```

## SHEET_KEYS

```ts
export const SHEET_KEYS: readonly Key[]
```

## keysOf

```ts
export function keysOf(p: Part, cut: boolean): readonly Key[]
```

The next clip only where there is one.

## FLASH

```ts
export const FLASH: Omit<Key, "key"> & { key: "flash" };
```

The formula for how bright an effect flashes. It belongs to the whole effect, not to a part.

## BY_ITSELF

```ts
export const BY_ITSELF: readonly string[]
```

Names a slider cannot take, because a formula already knows them.

### Behaviours

- `offers the next clip only where there is one`
