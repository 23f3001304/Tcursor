# src/editor/controls/surfaces/ConfirmDialog.tsx

A question before something happens, on the editor's own glass sheet (`shell/dialogs/Sheet.md`).

## ConfirmDialog

```tsx
export function ConfirmDialog({ open, title, body, confirmLabel, danger, dontAskLabel, onConfirm, onCancel }: {
  open: boolean; title: string; body: string; confirmLabel: string; danger?: boolean;
  dontAskLabel?: string; onConfirm: (dontAsk: boolean) => void; onCancel: () => void;
}): JSX.Element
```

- Focus starts on Cancel. Escape and a click outside cancel. Enter confirms, unless the person has moved with Tab onto a button, which Enter then presses.
- `danger` makes the confirm button red. Use it only for something that destroys work.
- `dontAskLabel` adds a switch. It is off every time the dialog opens, and its state is handed to `onConfirm` so the caller decides what to remember.

### Used by

- `src/editor/hooks/input/useMoveModeGuard.tsx`
- `src/editor/panels/captions/CaptionsPanel.tsx`
