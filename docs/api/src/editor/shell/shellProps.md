# src/editor/shell/shellProps.ts

The one bundle of editor state and actions that `Editor` hands down to the shell, the sidebars and the timeline.

## ShellProps

```ts
export interface ShellProps {
  folder: string;
  doc: EditDoc;
  sel: string | null;
  picks: Picks;
  edits: Edits;
  auto: Auto;
  line: RefObject<Engine | null>;
  lineUi: LineUi;
  sound: Sound;
  quiet: readonly Span[];
  hints: readonly Block[];
  focusWords: () => void;
  ask: (text: string) => void;
  plan: Plan;
  openAi: () => void;
  openMaking: () => void;
  openVoices: () => void;
  captions: Transcribe;
  writeCaptions: () => void;
  dur: number;
  filmed: number;
  timeMsRef: RefObject<number>;
  playing: boolean;
  muted: boolean;
  volume: number;
  setVolume: Dispatch<SetStateAction<number>>;
  quality: number;
  setQuality: (q: number) => void;
  onMuteToggle: () => void;
  running: boolean;
  aimMode: boolean;
  aimPoint: [number, number] | null;
  setAimOn: Dispatch<SetStateAction<boolean>>;
  moveMode: boolean;
  onMoveMode: (want: boolean) => void;
  arrangeSeg: LayoutSeg | null;
  arrangeOn: boolean;
  onArrange: () => void;
  camDraftRef: RefObject<CamPose | null>;
  srcUrl: string;
  webcamSrc: string;
  audioUrl: string;
  film: FilmAudio;
  bg: StageBg;
  map: TimeMap;
  outDoc: EditDoc;
  track: CamSample[];
  layout: PreviewLayout | null;
  layoutPresets: LayoutPresets | null;
  clicks: ClickSample[];
  cursorSpr: CursorPackDto | null;
  cursorKnd: CursorKindSample[];
  cursorLyr: CursorLayerDto | null;
  osCursor: boolean;
  thumbs: string[];
  hasWebcam: boolean;
  aspectLocked: boolean;
  onTime: (ms: number) => void;
  onSeek: (ms: number) => void;
  onPlayToggle: () => void;
  onAspect: (a: Aspect) => void;
  onDuration: (ms: number) => void;
  aimAt: (x: number, y: number) => void;
  applyOp: (op: EditOp) => Promise<EditDoc | null>;
  saveDocSettings: (s: EditDoc["settings"]) => void;
  reloadDoc: () => void;
  retryMedia: () => void;
  notice: Notice | null;
  toast: ToastMsg | null;
  dismissToast: () => void;
}
```

- `doc` is the project as saved, on the recording's clock. `outDoc` is the same after cuts, speed and clips (`map`), which is what the preview draws.
- `picks` is what is selected and the open section. `sel` is the id when exactly one thing is picked.
- `edits`, `auto` and `plan` are the actions on the project.
- `objects` and `picking` are the found objects and the one that is being shown in the picture.
- `openAi` opens the AI part of the settings, `openMaking` the part about making pictures.
- The rest is media, playback state, the preview's modes and the save and error callbacks.

It is assembled in `src/editor/model/shellProps.ts` (`buildShellProps`).

### Used by

- `EditorShell`, `ShellStage`, `ItemPanel`, `SectionPage`, the Add box, the picture menu and the timeline.
