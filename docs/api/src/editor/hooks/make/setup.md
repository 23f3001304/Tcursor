# src/editor/hooks/make/setup.ts

How making is set up, the same on every page.

## status

```ts
const status = store<MakeStatus | null>(null);
```

The status, once it was read.

## fetching

```ts
const fetching = store<MakeNow | null>(null);
```

How far the fetching is.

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

## removePack

```ts
export const removePack = (key: MakePack["key"])
```

Removes a pack.

## stopFetching

```ts
export const stopFetching = ipc.makeFetchStop;
```

Stops the fetching.

## fetchPack

```ts
export async function fetchPack(key: MakePack["key"]): Promise<void>
```

Fetches a pack and follows it. It goes on when the settings are closed.

## useFetching

```ts
export const useFetching = fetching.use;
```

How far it is, or nothing.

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
