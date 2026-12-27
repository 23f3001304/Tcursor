# src/editor/panels/layout/LookName.tsx

The box for naming something that is saved: a look or an effect.

## LookName

```tsx
export function LookName({ initial, what, check, onCommit, onCancel }): JSX.Element
```

`what` is the word for it, "look" when it is missing. `check` returns a problem to show, or `null`. Enter saves, Escape cancels, and keys do not reach the editor's shortcuts. The box takes one character more than the limit, so a too long name can be reported.
