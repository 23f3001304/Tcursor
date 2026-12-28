# src/editor/model/shellProps.ts

Builds the one `ShellProps` object the editor shell takes (declared in `shell/shellProps.ts`) from the editor's hook results. It keeps that mapping out of `Editor.tsx`.

## ShellView

```ts
export interface ShellView { sel, picks, timeMsRef, muted, volume, setVolume, quality, setQuality,
  aimMode, aimPoint, setAimOn, moveMode, camDraftRef, onDuration, openAi, openMaking }
```

The part of `ShellProps` that is `Editor`'s own view state and not a hook's return. It is a type so the component cannot drift from what the shell needs.

## buildShellProps

```ts
export function buildShellProps(a: { folder, doc, session, cb, arrange, editing, view }): ShellProps
```

Takes the fields it needs from the session by name, then spreads `editing`, `view`, `cb` and `arrange` over them.

Derived fields:

- `outDoc` is the session's output-time document, or `doc` when there is none.
- `hasWebcam` is `hasWebcamSignal(session.layout)`.
- `aspectLocked` is true while the duration is not yet known.
