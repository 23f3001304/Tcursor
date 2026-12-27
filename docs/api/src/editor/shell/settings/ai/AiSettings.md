# src/editor/shell/settings/ai/AiSettings.tsx

Which AI edits for the user, and what it needs.

## WAYS

The three ways everybody has.

## CLI

The fourth, for development. It is shown only when `ai.json` says so.

## AiSettings

```tsx
export function AiSettings({ first }: { first?: boolean }): JSX.Element | null
```

The choice, and below it only what belongs to it: key, model and permission, or the line for their own Claude, or a word about Ollama. `first` scrolls the sheet to this part, for somebody who came from the Ask box.

These settings belong to the app and not to the project, so nothing here is written into `edit.json`.

### Used by

- `src/editor/shell/settings/EditorSettingsDialog.tsx`.
