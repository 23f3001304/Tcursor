# src/editor/director/run/useWaiting.ts

Finds a plan that the user's own Claude left beside the project.

## useWaiting

```ts
export function useWaiting(folder: string, found: (plan: DirectorPlan) => void): void
```

Looks when the editor opens and each time its window gets the focus, which is when somebody comes back from their Claude.
