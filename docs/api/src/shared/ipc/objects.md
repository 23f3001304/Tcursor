# src/shared/ipc/objects.ts

The commands and events for finding objects (`objects/commands.md`).

## Busy

```ts
interface Busy { line: string; part: number; }
```

A line in plain words and how much is done, from 0 to 1.

## ObjectsState

```ts
interface ObjectsState { folder: string; // The ids of those whose shape is there. found: string[]; // `left_s`: about how many seconds it still takes, once that can be said. now: (Busy & { id: string; left_s?: number | null }) | null; // The ids of those that were not found, and why. trouble: [string, string][]; }
```

How far the objects of a project are.

## Lit

```ts
interface Lit { object: FilmObject; // Its shape as a white picture. A box has none, and neither has something that was not found. shape: string | null; }
```

An object with what was read off the picture, and its shape to lay over it.

## OBJECTS_NOW

```ts
const OBJECTS_NOW
```

The event that tells how the search goes on.

## objectsFind

```ts
const objectsFind
```

Gives the objects as they are now and has the missing ones found.
