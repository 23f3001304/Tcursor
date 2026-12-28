import type { Notice } from "../stage/StageNotice";
import type { Dispatch, RefObject, SetStateAction } from "react";
import type { TimeMap } from "../../shared/math/remap";
import type { Aspect, EditDoc, EditOp, LayoutSeg } from "../../shared/edit";
import type {
  CamSample,
  ClickSample,
  CursorKindSample,
  CursorLayerDto,
  CursorPackDto,
  LayoutPresets,
  PreviewLayout,
} from "../../shared/ipc";
import type { CamPose } from "../stage/camera/cameraMoves";
import type { StageBg } from "../stage/canvas/stageBg";
import type { Plan } from "../director/plan/usePlan";
import type { Objects } from "../hooks/doc/useObjects";
import type { Transcribe } from "../hooks/doc/useTranscribe";
import type { ToastMsg } from "./dialogs/Toast";
import type { Picking } from "../hooks/input/usePicking";
import type { Picks } from "../hooks/input/usePicks";
import type { Auto } from "../hooks/edits/makeAuto";
import type { Edits } from "../hooks/edits/makeEdits";
import type { FilmAudio } from "../hooks/doc/useFilmSounds";
import type { Sound } from "../hooks/doc/useMediaAssets";
import type { Engine } from "../timeline/engine/Engine";
import type { Block, Span } from "../timeline/model/blocks";
import type { LineUi } from "../timeline/useLineUi";

export interface ShellProps {
  folder: string;
  doc: EditDoc;
  sel: string | null;
  picks: Picks;
  objects: Objects;
  picking: Picking;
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
  // The recording alone, without the scenes that stand after it on the timeline.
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
