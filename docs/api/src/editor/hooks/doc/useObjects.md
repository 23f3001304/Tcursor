# src/editor/hooks/doc/useObjects.ts

Has the shapes of the project's objects found while the user goes on working.

## Objects

```ts
interface Objects { found: readonly string[]; now: ObjectsState["now"]; trouble: ObjectsState["trouble"]; again: (id: string) => void; stop: () => void }
```

What is found, what is being looked for, and what went wrong.

## useObjects

```ts
function useObjects(folder: string, doc: EditDoc | null): Objects
```

Asks for the shapes whenever the objects change, and listens to how it goes on. When a project is opened, shapes that belong to nothing are deleted. Those that were not found for want of the models are tried again once these have come.
