# src/editor/shell/dialogs/EditorDialogs.tsx

The two sheets the editor itself opens: shortcuts and project settings.

## EditorDialogs

```tsx
export function EditorDialogs({ settings, objects, showShortcuts, onCloseShortcuts, settingsAt, onCloseSettings,
  onSaveSettings, onApplyMotion }: { ... }): JSX.Element
```

Owns no state. `settingsAt` is empty while the settings are closed, else the part they open at. The open flags live in `useEditorModals`, which is also what the keymap's `modalOpen` is worked out from.

`onApplyMotion` is an edit of the document (`{ op: "apply_motion_default" }`), not a settings write, so it is a prop of its own and reaches the settings sheet as `onApplyToAll`.

### Used by

- `src/editor/Editor.tsx`
