# src/editor/shell/settings/EditorSettingsDialog.tsx

The settings. The first page is about the project: what belongs to the whole video and has no page in the sidebar. Theme, zooms at the clicks, how things move, and one Fine-tune.

Cursor, clicks, background, captions, sound and camera are set in the sidebar and are not repeated here. The size of the screen is on the Camera page, which a recording without a camera does not have; its Background page has the padding instead.

## ProjectSettings

```tsx
export function ProjectSettings({ settings, onSaveSettings, onApplyToAll }: {
  settings: EditDoc["settings"];
  onSaveSettings: (next: EditDoc["settings"]) => void;
  onApplyToAll: () => void;
}): JSX.Element
```

The content of the sheet. Every change saves the full settings object with one part replaced, so each is one undo step.

Three things are also written into the app's own settings (`applyUi.md`): the theme and the accent colour, because they are the app's look, and "Zoom at my clicks when a recording opens", because a new project is seeded from the settings the recorder saved with it. Written only to this project, that switch would never do anything.

Fine-tune holds `ZoomTuning`, the accent colour used by titles and captions, the switch that replays AI edits with a pointer, and the reset. The reset covers what this sheet shows except the theme: `DEFAULT_ZOOM`, `DEFAULT_MOTION` and `DEFAULT_EXTRAS`.

## PAGE

```ts
const PAGE: Record<SettingsAt, SettingsPage>
```

Which page each way into the settings opens.

## EditorSettingsDialog

```ts
export function EditorSettingsDialog({ at, onClose, settings, onSaveSettings, onApplyToAll }): JSX.Element
```

The settings in a `Sheet` of a fixed size, with the pages on the left: `ProjectSettings`, `AiSettings`, `MakingSettings` and `ModelsSettings`. `at` is empty while it is closed and otherwise says what somebody came for. While it closes, the page stays.

### Used by

- `src/editor/shell/dialogs/EditorDialogs.tsx`
