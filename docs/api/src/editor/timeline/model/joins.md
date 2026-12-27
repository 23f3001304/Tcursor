# src/editor/timeline/model/joins.ts

Where one piece of film meets the next, which is where a change-over belongs.

## Join

```ts
export interface Join { from: number; at: number }
```

The last piece stops at `from` and the next one starts at `at`, both in time of the recording. They are the same moment after a split.

## JOIN_NEAR_MS

```ts
export const JOIN_NEAR_MS = 1500;
```

## joinsOf

```ts
export function joinsOf(doc: EditDoc, dur: number): Join[]
```

Between clips in the order they play, and around a part that was taken out. A cut that only shortens the start or the end is no join.

## joinNear

```ts
export function joinNear(joins: readonly Join[], t: number, near = JOIN_NEAR_MS): Join | null
```

The nearest one, from either side of it.

## cutAt

```ts
export const cutAt = (looks: readonly Look[], at: number): Look | undefined
```

The effect that changes over at this join, if there is one.

### Behaviours

`joins.test.ts`.
