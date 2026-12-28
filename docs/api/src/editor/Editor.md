# src/editor/Editor.tsx

The editor for one recording. It holds a little view state, calls the editor's hooks and puts the top bar, the timeline and the dialogs into `EditorShell`.

## Editor

```tsx
export function Editor({ folder, onClose }: { folder: string; onClose: () => void }): JSX.Element
```

- `folder` is the project folder. Every backend call uses it.
- `onClose` goes back to the recorder. The editor does not switch views itself.

### What it holds

The playhead lives in a `TimeStore`, not in React state, so a tick redraws only what reads the time. `Editor` keeps the aim switch, the video's real length, preview quality, mute, volume and the camera drag draft.

The rest comes from hooks:

- `useEditorSession` - the project, its media, the undo history, the edit queue and the export state.
- `usePicks` - what is picked and which sidebar section is open.
- `useEditing` - adding and changing things, the timeline engine, captions, and the AI and tidy plan.
- `useObjects` - the shapes of the objects that effects are for, found while the user works.
- `usePicking` - showing such an object in the picture.
- `useEditorCallbacks` - playback, seeking and aspect.
- `useMoveModeGuard`, `useArrangeMode`, `useEditorModals`, `useEditorKeymap` with `keyJobs`.

`buildShellProps` joins these into the one `ShellProps` object.

### Rules

- Aiming a zoom needs a picked zoom with a fixed target. It is off while camera Move mode or arranging is on, because all three use the pointer on the picture.
- While arranging, Escape belongs to arrange mode (`escOwned`), and while an object is picked it ends that.
- The project's theme and accent are applied whenever its interface settings change.
- Until the project is read it shows "Opening your recording", or the error notice.

Changes to motion defaults from Settings go through `applyOp` (`apply_motion_default`), so they undo as one step.
