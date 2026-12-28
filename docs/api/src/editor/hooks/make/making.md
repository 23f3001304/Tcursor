# src/editor/hooks/make/making.ts

The request that is being put together and the one that runs. Both stay when another page opens.

## Making

```ts
export type Making = MakeKind | "model";
```

The kinds, and a 3D model.

## MakeState

```ts
export interface MakeState
```

The kind, what it should look like, how far it is, and what went wrong.

## state

```ts
const state = store<MakeState>({ kind: "object", like: null, now: null, error: "" });
```

The one state.

## set

```ts
const set = (next: Partial<MakeState>)
```

Changes a part of it.

## useMaking

```ts
export const useMaking = state.use;
```

The state for a component.

## pickKind

```ts
export const pickKind = (kind: Making)
```

Picks the kind.

## stopMaking

```ts
export const stopMaking = ipc.makeStop;
```

Stops what runs.

## makeLike

```ts
export function makeLike(a: Asset | null): void
```

Takes an asset as the look of the next one, and its kind if it was made here.

## makeAsset

```ts
export async function makeAsset(ask: MakeAsk): Promise<void>
```

Makes something and puts it first on the shelf. A stop is no error.

## makeFrom

```ts
export function makeFrom(say: string): Promise<void>
```

The same from the words and what is picked.
