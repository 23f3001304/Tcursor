# src/editor/shell/dialogs/Toast.tsx

The short message that drops in at the top of the picture: undo, redo, a warning from an export.

## toastMs

```ts
export const toastMs = (text: string) => number
```

How long a message stays: 1.6 s and 45 ms more for every character, so a word is brief and a sentence can be read. `truncateToastText` caps the length, which caps this at about 7 s.

## ToastMsg

```ts
export interface ToastMsg { id: number; text: string }
```

`id` counts up with every message, so the same text twice in a row still animates as a new one.

## useUndoToast

```ts
export function useUndoToast(): { msg: ToastMsg | null; onSwap: (kind: "undo" | "redo") => void; push: (text: string) => void; dismiss: () => void }
```

- `push` - shows a message, shortened by `truncateToastText`.
- `onSwap` - `push("Undone")` or `push("Redone")`, wired to `useEditHistory`, so it fires once per real undo or redo.
- `dismiss` - clears it.

## Toast

```tsx
export function Toast({ msg, onDone }: { msg: ToastMsg | null; onDone: () => void }): JSX.Element
```

One `.e-toast` (styled in `shell.css`), `role="status"`. It springs in from above and leaves the same way; a new message pushes the old one out while it is still leaving (`popLayout`). Calls `onDone` after `toastMs(msg.text)`, restarting on every new message.

### Used by

- `src/editor/shell/ShellStage.tsx`
