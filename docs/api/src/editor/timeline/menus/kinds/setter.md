# src/editor/timeline/menus/kinds/setter.ts

Small helpers for the menu choices of one kind.

## setter

```ts
export const setter = (p: ShellProps, hits: Picked["hits"]) =>
  (kind, make: (h) => EditOp | EditOp[]) => void
```

Runs `make` on every picked thing of that kind and sends the result as one edit, so one undo reverts it.

## pairs

```ts
export const pairs = <T>(all: readonly { value: T; label: string }[]): Choice<T>[]
```

Turns an option list into menu choices.

## labelOf

```ts
export const labelOf = <T>(all: readonly { value: T; label: string }[], v: T | null) => string | undefined
```
