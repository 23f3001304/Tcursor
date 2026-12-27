# src/editor/inspectors/graphic/parts/signs.ts

Icons by their names.

## findSigns

```ts
export async function findSigns(words: string): Promise<Sign[]>
```

Asks the engine, and remembers what it draws.

## useSign

```ts
export function useSign(name: string): Sign | null
```

The outlines of one icon, asked for once.
