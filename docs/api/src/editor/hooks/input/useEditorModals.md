# src/editor/hooks/input/useEditorModals.ts

Which of the editor's two sheets is open, shortcuts or settings, and the one flag the rest of the editor cares about.

## SettingsAt

```ts
export type SettingsAt = "" | "all" | "ai" | "making" | "voices";
```

Where the settings open, if they are open.

## useEditorModals

```ts
export function useEditorModals(blocked: boolean): {
  dialog: { showShortcuts, onCloseShortcuts, settingsAt, onCloseSettings };
  shortcutsOpen: boolean; modalOpen: boolean;
  openSettings: () => void; openAi: () => void; openMaking: () => void; openVoices: () => void; toggleShortcuts: () => void;
}
```

- `blocked` is a third thing that makes the editor modal without being one of these sheets.
- `dialog` is spread onto `EditorDialogs`, so its names are that component's props.
- `settingsAt` is empty while the settings are closed. `openSettings` opens them at the top, `openAi` at their AI part, for the Ask box, and `openMaking` at making pictures, for the Graphics page.
- `modalOpen` makes every global shortcut inert, so that `z` typed behind a sheet adds no zoom. The AI's plan is not in it: it is a card and not a modal, and shortcuts stay live while the user reads it.
- `shortcutsOpen` goes to the keymap by itself too, so that `?` can still close the shortcuts while they are the open sheet.

### Used by

`Editor` (`src/editor/Editor.tsx`).
