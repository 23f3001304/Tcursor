import type { Dispatch, RefObject, SetStateAction } from "react";
import type { EditDoc } from "../../shared/edit";
import type { ShellProps } from "../shell/shellProps";
import type { Objects } from "../hooks/doc/useObjects";
import type { Picking } from "../hooks/input/usePicking";
import type { Picks } from "../hooks/input/usePicks";
import type { useEditorSession } from "../hooks/doc/useEditorSession";
import type { useEditorCallbacks } from "../hooks/input/useEditorCallbacks";
import type { useArrangeMode } from "../hooks/input/useArrangeMode";
import type { Editing } from "../hooks/edits/useEditing";
import { hasWebcamSignal } from "./editorData";

export interface ShellView {
  sel: string | null;
  picks: Picks;
  objects: Objects;
  picking: Picking;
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

export function buildShellProps(a: {
  folder: string;
  doc: EditDoc;
  session: ReturnType<typeof useEditorSession>;
  cb: ReturnType<typeof useEditorCallbacks>;
  arrange: ReturnType<typeof useArrangeMode>;
  editing: Editing;
  view: ShellView;
}): ShellProps {
  const { folder, doc, session: s, cb, arrange, editing, view } = a;
  return {
    folder,
    doc,
    outDoc: s.outDoc ?? doc,
    map: s.map,
    dur: s.dur,
    filmed: s.filmed,
    playing: s.playing,
    srcUrl: s.srcUrl,
    audioUrl: s.audioUrl,
    film: s.film,
    bg: s.bg,
    track: s.track,
    layout: s.layout,
    layoutPresets: s.layoutPresets,
    clicks: s.clicks,
    cursorSpr: s.cursorSpr,
    cursorKnd: s.cursorKnd,
    cursorLyr: s.cursorLyr,
    osCursor: s.osCursor,
    thumbs: s.thumbs,
    sound: s.sound,
    webcamSrc: s.webcamSrc,
    hasWebcam: hasWebcamSignal(s.layout),
    aspectLocked: s.dur <= 0,
    applyOp: s.applyOp,
    saveDocSettings: s.saveDocSettings,
    reloadDoc: s.reloadDoc,
    retryMedia: s.retryMedia,
    notice: s.notice,
    toast: s.toast,
    dismissToast: s.dismissToast,
    ...editing,
    ...view,
    ...cb,
    ...arrange,
  };
}
