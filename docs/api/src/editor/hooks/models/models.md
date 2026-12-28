# src/editor/hooks/models/models.ts

The downloads, the same on every page. They go on when the page that asked is closed.

## all

```ts
const all = store<Models | null>(null);
```

What was heard last.

## far

```ts
const far = store<ModelsFar | null>(null);
```

How far the one is that comes now.

## put

```ts
function put(next: Models): Models
```

Keeps an answer, unless a newer one is there.

## quiet

```ts
const quiet = (work: Promise<unknown>)
```

Work nobody waits for.

## hear

```ts
function hear()
```

Listens from the first page on that shows anything, and asks how it is now.

## fetchModel

```ts
export const fetchModel = (key: ModelKey)
```

Asks for one.

## stopModel

```ts
export const stopModel = (key: ModelsFar["key"])
```

Stops one, or the moving.

## removeModel

```ts
export const removeModel = (key: ModelKey)
```

Takes one away.

## moveModels

```ts
export const moveModels = (folder: string)
```

Moves everything.

## useModels

```ts
export function useModels(): Models | null
```

Everything.

## useModel

```ts
export const useModel = (key: ModelKey): ModelLine | undefined
```

One of them.

## useFar

```ts
export const useFar = far.use;
```

How far the one is that comes now.

## useReady

```ts
export const useReady = (): string
```

Which ones are there, as one text that changes when they do. What depends on a model reads itself again then.
