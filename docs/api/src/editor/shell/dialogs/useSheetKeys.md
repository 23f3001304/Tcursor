# src/editor/shell/dialogs/useSheetKeys.ts

Focus and keys of an open `Sheet`.

## stopsIn

```ts
const stopsIn = (box: HTMLElement) => HTMLElement[]
```

What Tab can reach inside the sheet, in order.

## useSheetKeys

```ts
export function useSheetKeys(box: RefObject<HTMLDivElement | null>, { here, onClose, onEnter, closeKey }): (e: KeyboardEvent) => void
```

Returns the sheet's `onKeyDown`. `here` is true from opening until the sheet starts to leave.

**Focus.** On opening, focus goes to the first button inside `[data-start]` (Cancel, for a question), else to the sheet itself. When the sheet starts to leave, focus returns to what had it. That return is a passive effect: React puts focus back where it was after its own DOM changes, so a layout effect's cleanup would be undone.

**Keys.** Nothing pressed in the sheet reaches the editor's own shortcuts behind it, which matters for the dialogs `modalOpen` does not know about (the one in the captions page). The exception is Ctrl combinations in a sheet without `onEnter`, so undo still works while the settings are open. Escape closes unless a control already used it (an open picker, a number being typed). Tab wraps at both ends. Enter runs `onEnter`, until the person has moved with Tab onto a button; from then on Enter presses that button.

**Lost focus.** If focus falls to the page, for example because the focused button went away, a capture listener on `window` takes the next key back, puts focus on the sheet, and still lets Escape close it.
