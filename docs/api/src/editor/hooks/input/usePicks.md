# src/editor/hooks/input/usePicks.ts

What is picked, where it was picked, and which tool page is open.

## PickedFrom

```ts
export type PickedFrom = "line" | "stage" | "list"
```

A pick from a list does not open the item's panel, so the person stays in the list.

## usePicks

```ts
export function usePicks(doc: EditDoc | null): Picks
```

- `picks` are the ids, `sel` is the id when exactly one is picked, `picked` describes them.
- `onItem` is true when something is picked from anywhere but a list.
- `section` is the tool page. It is remembered and a pick never changes it.
- `openItem` turns a list pick into a normal one, which opens its panel.
- Picking the same ids again keeps the same state object, so nothing redraws.

## Picks

```ts
export type Picks = ReturnType<typeof usePicks>
```

### Behaviours

`usePicks.test.tsx`: a pick opens its panel and leaves the tool page alone; the panel stays open when another tool page is opened; a caption picked in the list stays shut until asked for.
