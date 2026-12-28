import type { RefObject } from "react";
import type {
  CamSample,
  ClickSample,
  CursorPackDto,
  CursorKindSample,
  CursorLayerDto,
  PreviewLayout,
  LayoutPresets,
} from "../../shared/ipc";
import type {
  CaptionStyle,
  CursorSettings,
  ClickFxSettings,
  GradeSettings,
  LightSettings,
  ZoomSettings,
} from "../../hud/settings/settings";
import type {
  Caption,
  CameraMove,
  Clip,
  EditDoc,
  EditOp,
  EffectRegion,
  LayoutSeg,
  Look,
  TextItem,
  Zoom,
} from "../../shared/edit";
import type { CamPose } from "./camera/cameraMoves";
import type { Notice } from "./StageNotice";
import type { StageBg } from "./canvas/stageBg";
import type { PicturePress } from "./pick/thingAt";
import type { MenuPoint } from "../menu/types";
import type { TimeMap } from "../../shared/math/remap";
import type { Picking } from "../hooks/input/usePicking";

export interface StageProps {
  folder: string;
  src: string;
  webcamSrc: string;
  track: CamSample[];
  layout: PreviewLayout | null;
  layoutPresets: LayoutPresets | null;
  layoutSegs: LayoutSeg[];
  cameraMoves: CameraMove[];
  zooms: Zoom[];
  zoomSettings: ZoomSettings;
  clicks: ClickSample[];
  bg: StageBg;
  map: TimeMap;
  clips: Clip[];
  motionEasing: string;
  cursorSprites: CursorPackDto | null;
  cursorKinds: CursorKindSample[];
  cursorLayer: CursorLayerDto | null;
  osCursorInVideo: boolean;
  cursor: CursorSettings;
  effects: EffectRegion[];
  looks: Look[];
  clickfx: ClickFxSettings;
  grade: GradeSettings;
  light: LightSettings;
  captions: Caption[];
  texts: TextItem[];
  capStyle: CaptionStyle;
  accent: [number, number, number];
  audioSrc: string;
  // The added sounds, on the clock of the finished film.
  filmSrc: string;
  muted: boolean;
  volume: number;
  timeMs: number;
  playing: boolean;
  moveMode: boolean;
  aimPoint: [number, number] | null;
  aimMode: boolean;
  arrangeSeg: LayoutSeg | null;
  sel: string | null;
  outline: [number, number, number, number] | null;
  picking: Picking;
  // The ids of the objects whose shapes are there.
  found: string;
  camDraftRef: RefObject<CamPose | null>;
  onTime: (ms: number) => void;
  onSeek: (ms: number) => void;
  onDuration: (ms: number) => void;
  onPress: (press: PicturePress) => void;
  onMenu: (press: PicturePress, at: MenuPoint) => void;
  onAimAt: (x: number, y: number) => void;
  onApply: (op: EditOp) => Promise<EditDoc | null>;
  onWords: () => void;
  onRetryMedia: () => void;
  notice?: Notice | null;
}
