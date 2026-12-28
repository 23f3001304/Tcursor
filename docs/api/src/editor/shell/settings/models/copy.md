# src/editor/shell/settings/models/copy.ts

What the downloads are called and what they are for.

## NAMES

```ts
export const NAMES: Record<ModelKey, { name: string; card?: number }>
```

The name of each one, and the graphics card it was made for in GB. A Rust test reads this file and holds it to the keys over there.

## ModelGroup

```ts
export interface ModelGroup { title: string; say: string; tile: Mark; of: ModelKey[] }
```

One thing TCursor can do with a model.

## GROUPS

```ts
export const GROUPS: ModelGroup[]
```

All of them, in the order of the page.

## size

```ts
export function size(bytes: number): string
```

A size for people, the same way as `packs/fetch.rs` says it.

## gb

```ts
export const gb = (mib: number)
```

The memory of a graphics card.

## tooSmall

```ts
export const tooSmall = (key: ModelKey, card): boolean
```

Whether the graphics card is smaller than it was made for. It can be downloaded all the same.
