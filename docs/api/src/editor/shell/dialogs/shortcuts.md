# src/editor/shell/dialogs/shortcuts.ts

The list the shortcuts sheet shows.

## Shortcut

```ts
export interface Shortcut { keys: string[]; and?: string; does: string }
```

`keys` become one key cap each; `and` is a plain-text gesture after them ("drag the ruler").

## KEY_ROWS

```ts
export const KEY_ROWS: Record<NonNullable<KeyAction>, Shortcut>
```

One row for every action of `model/keymap.ts`. It is typed on the keymap's own union, so an action added there fails the type check until it is described here, and `shortcuts.test.ts` presses each listed key through `keyAction` to prove it does what the row says.

## SHORTCUTS

```ts
export const SHORTCUTS: { name: string; rows: Shortcut[] }[]
```

The groups in the order they are shown. Undo, redo and the ruler gesture are written here directly because they are not keymap actions (`hooks/doc/useEditHistory.ts`, `timeline/useRangeSelect.ts`). The test also fails when a keymap row is in no group.
