# src/editor/panels/layout/named.ts

Names in a list the person keeps: looks of a text and effects.

## Named

```ts
export interface Named { id: string; name: string }
```

## nameError

```ts
export function nameError(name: string, list: readonly Named[], except?: string): string | null
```

`null` when the name can be used. `except` is the one that is being renamed.

## nextId

```ts
export function nextId(prefix: string, list: readonly Named[]): string
```

### Used by

`saved/textLooks.ts`, `effects/yours/ownEffects.ts` and the pages that ask for a name.
