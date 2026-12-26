# src/editor/controls/fields/Shelf.tsx

A `Cards` grid that shows only a few options until asked for all of them.

## ShelfOption

```ts
export interface ShelfOption extends CardOption<string> { group?: string }
```

## firstFew

```ts
export function firstFew(options: ShelfOption[], value: string | null, count: number): ShelfOption[]
```

The first `count` options. When the picked one is not among them it replaces the last, so the pick is always on screen.

## groupsOf

```ts
export function groupsOf(options: ShelfOption[]): { name: string; options: ShelfOption[] }[]
```

Splits options by `group`, in the order each group first appears. No group is the group `""`.

## Shelf

```tsx
export function Shelf({ label, many, options, value, onChange, count, cols = 3, bare = false, tail }): JSX.Element
```

With more than `count` options a button reads "All N many", then "Show fewer". When open and there is more than one group, each group gets its own heading and grid. `tail` goes after the last grid.
