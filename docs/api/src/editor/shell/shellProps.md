# src/editor/shell/shellProps.ts

The one bundle of editor state and actions that `Editor` hands down to the shell, the sidebars and the timeline.

## ShellProps

```ts
export interface ShellProps { folder; doc; outDoc; map; sel; picks; edits; auto; line; lineUi; plan; ask; captions; ... }
```

- `doc` is the project as saved, on the recording's clock. `outDoc` is the same after cuts, speed and clips (`map`), which is what the preview draws.
- `picks` is what is selected and the open section. `sel` is the id when exactly one thing is picked.
- `edits`, `auto` and `plan` are the actions on the project.
- `objects` and `picking` are the found objects and the one that is being shown in the picture.
- `openAi` opens the AI part of the settings.
- The rest is media, playback state, the preview's modes and the save and error callbacks.

It is assembled in `src/editor/model/shellProps.ts` (`buildShellProps`).

### Used by

- `EditorShell`, `ShellStage`, `ItemPanel`, `SectionPage`, the Add box, the picture menu and the timeline.
