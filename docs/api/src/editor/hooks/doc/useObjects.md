# src/editor/hooks/doc/useObjects.ts

Has the shapes of the project's objects found while the user goes on working.

## Objects

```ts
interface Objects { found: readonly string[]; now: ObjectsState["now"]; trouble: ObjectsState["trouble"]; models: Models | null; fetching: Busy | null; fetchWhy: string; fetch: () => void; stopFetch: () => void; remove: () => void; again: (id: string) => void; stop: () => void; }
```

What is found, what is being looked for, what went wrong, and the state of the models. `fetchWhy` also says why they could not be removed.

## useObjects

```ts
function useObjects(folder: string, doc: EditDoc | null): Objects
```

Asks for the shapes whenever the objects change, and listens to how it goes on. When a project is opened, shapes that belong to nothing are deleted.
