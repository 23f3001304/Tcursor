# src/editor/shell/settings/ai/KeyField.tsx

The field for the key.

## KeyField

```tsx
export function KeyField({ stored, label, keep }: { stored: boolean; label: string; keep: (key: string) => Promise<unknown> }): JSX.Element
```

The key goes from this field to the Windows Credential Manager and never comes back. When one is stored, only that fact is shown, with a button to remove it. The field is emptied as soon as the key is saved.

### Used by

- `AiSettings.tsx` and `../making/MakingSettings.tsx`. `label` says whose key it is, and `keep` stores it.
