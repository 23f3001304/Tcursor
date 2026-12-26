# src/editor/model/timeStore.ts

The playhead as a small store outside React state, so a tick redraws only what reads the time.

## TimeStore

```ts
export interface TimeStore { get: () => number; set: (ms: number) => void; subscribe: (fn: () => void) => () => void; ref: RefObject<number> }
```

`ref.current` always reads the live time. It suits code that needs the time when something happens and must not redraw on a tick.

## createTimeStore

```ts
export function createTimeStore(initial = 0): TimeStore
```

Setting the same value again tells no one.

## TimeProvider

```ts
export const TimeProvider
```

The context provider. `Editor` creates one store per editor.

## useTimeStore

```ts
export const useTimeStore: () => TimeStore
```

The store, without subscribing to it.

## useTimeOf

```ts
export function useTimeOf<T extends string | number | boolean | null | undefined>(read: (ms: number) => T): T
```

Redraws only when `read(time)` changes, for example when the caption under the playhead changes. `read` must return a plain value, so that two reads can be compared.

## useTimeMs

```ts
export const useTimeMs: () => number
```

The time itself. It redraws on every tick.

### Behaviours

- `keeps the live ref in step with the store and skips a repeated value`
- `renders again only when the value it reads changes, unlike useTimeMs`
