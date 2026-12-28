# src/editor/hooks/make/setup.ts

How making is set up, the same on every page. It is read again whenever a model has come or gone (`models/models.md`).

## status

```ts
const status = store<MakeStatus | null>(null);
```

The status, once it was read.

## loadMaking

```ts
export const loadMaking = ()
```

Reads the status.

## chooseMaking

```ts
export const chooseMaking = (change: MakeChange)
```

Changes a choice.

## setMakingKey

```ts
export const setMakingKey = (of: MakeService, key: string)
```

Keeps or removes a key.

## useMakeStatus

```ts
export function useMakeStatus(): MakeStatus | null
```

The status, read again when a page opens.

## canMake

```ts
export const canMake = (s: MakeStatus | null): boolean
```

Whether anything can be made now.
