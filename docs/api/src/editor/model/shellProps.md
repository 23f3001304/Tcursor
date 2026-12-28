# src/editor/model/shellProps.ts

Builds the one `ShellProps` object the editor shell takes (declared in `shell/shellProps.ts`) from the editor's hook results. It keeps that mapping out of `Editor.tsx`.

## ShellView

```ts
export interface ShellView {
  sel: string | null;
  picks: Picks;
  timeMsRef: RefObject<number>;
  muted: boolean;
  volume: number;
  setVolume: Dispatch<SetStateAction<number>>;
  quality: number;
  setQuality: (q: number) => void;
  aimMode: boolean;
  aimPoint: [number, number] | null;
  setAimOn: Dispatch<SetStateAction<boolean>>;
  moveMode: boolean;
  camDraftRef: ShellProps["camDraftRef"];
  onDuration: (ms: number) => void;
  openAi: () => void;
  openMaking: () => void;
  openVoices: () => void;
}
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
