# src/shared/ipc/objects.ts

The commands and events for finding objects (`objects/commands.md`).

## Busy

```ts
interface Busy { line: string; part: number; }
```

A line in plain words and how much is done, from 0 to 1.

## ObjectsState

```ts
interface ObjectsState { folder: string; // The ids of those whose shape is there. found: string[]; now: (Busy & { id: string }) | null; // The ids of those that were not found, and why. trouble: [string, string][]; }
```

How far the objects of a project are.

## Models

```ts
interface Models { there: boolean; size: string; // What is still missing when some of it is there already. left: string | null; }
```

Whether the models are there and how large they are.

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

## objectsRemove

```ts
const objectsRemove: () => Promise<Models>
```

Deletes the models that were fetched, and answers how things are now.
