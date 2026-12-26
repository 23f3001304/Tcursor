# src/editor/shell/settings/applyUi.ts

What a project's settings do to the running app: the theme and accent show at once, and the few settings that belong to the app as much as to the project are copied into the app's own.

## applyProjectUi

```ts
export function applyProjectUi(ui: InterfaceSettings): void
```

`applyTheme(ui.theme, ui.accent)`: stamps `data-theme` and `--accent` on the document root. `Editor` calls it in an effect keyed on `doc.settings.ui`, so it runs on mount (the project's look wins over whatever the HUD stamped) and after every settings save, undo or redo.

## AppSettingsIo

```ts
export interface AppSettingsIo { getSettings: () => Promise<Settings>; setSettings: (s: Settings) => Promise<void> }
```

The two IPC calls `mirrorToApp` needs, given as an argument so the test never touches Tauri.

## AppPatch

```ts
export interface AppPatch { ui?: Partial<InterfaceSettings>; zoom?: Partial<ZoomSettings> }
```

The fields to copy, by part.

## mirrorToApp

```ts
export function mirrorToApp(patch: AppPatch, io?: AppSettingsIo): Promise<void>
```

Reads the app's settings, lays the patch over them and writes them back, so every field that is not in the patch survives. An IPC failure is swallowed: the project itself is already saved. Called only from the settings sheet, when the person changes the theme, the accent, or whether new recordings get zooms at the clicks.

### Used by

- `src/editor/Editor.tsx` - `applyProjectUi`, in an effect on `doc.settings.ui`.
- `src/editor/shell/settings/EditorSettingsDialog.tsx` - `mirrorToApp`.
