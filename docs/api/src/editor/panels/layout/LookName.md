# src/editor/panels/layout/LookName.tsx

The box for naming a saved look.

## LookName

```tsx
export function LookName({ initial, check, onCommit, onCancel }): JSX.Element
```

`check` returns a problem to show, or `null`. Enter saves, Escape cancels, and keys do not reach the editor's shortcuts. The box takes one character more than the limit, so a too long name can be reported.
