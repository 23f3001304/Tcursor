# src/editor/shell/dialogs/Sheet.tsx

The glass sheet every dialog of the editor is: project settings, the shortcuts list, and a question (`ConfirmDialog`). Its look lives in `dialogs.css`, which this file imports.

## SheetProps

```ts
export interface SheetProps {
  open: boolean; title: string; size: "ask" | "form" | "wide";
  onClose: () => void; onEnter?: () => void; closeKey?: string; children: ReactNode;
}
```

- `size` - `ask` is 340px and a question: no close button, `role="alertdialog"`. `form` is 420px, `wide` 620px; both have a header with a close button and expect a `.e-dlg-body.e-scroll` child, which scrolls when the window is short.
- `onEnter` - what Enter does. A sheet with it also keeps Ctrl shortcuts to itself.
- `closeKey` - a second key that closes the sheet, `?` for the shortcuts list.

## Sheet

```tsx
export function Sheet(p: SheetProps): JSX.Element | null
```

Drawn in a portal on `.editor`, or on `.hud` in the recorder, so the tokens resolve and nothing it is opened from can clip it or trap its layer. The host is looked up when the sheet first opens. Closing plays the exit through `AnimatePresence`.

## SheetBox

```tsx
function SheetBox(p: SheetProps): JSX.Element
```

The veil and the sheet are siblings: were the sheet a child of the fading veil, its `backdrop-filter` would have nothing to blur until the fade ended. While it leaves (`useIsPresent`), it takes no clicks. The veil's `mousedown` is prevented so a press outside does not first pull focus out of the sheet.
