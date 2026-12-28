import { useEffect, useMemo, useRef, useState } from "react";
import { applyProjectUi } from "./shell/settings/applyUi";
import { DEFAULT_PROXY_HEIGHT } from "../shared/ipc";
import { resolveTrim } from "../shared/edit";
import type { CamPose } from "./stage/camera/cameraMoves";
import { EditorShell } from "./shell/EditorShell";
import { EditorDialogs } from "./shell/dialogs/EditorDialogs";
import { ExportButton } from "./shell/top/ExportButton";
import { TopBar } from "./shell/top/TopBar";
import { moreMenu } from "./shell/top/moreMenu";
import { zoomTargetPoint } from "./stage/camera/zoomTargetMapper";
import { useViewMode } from "./stage/transport/viewMode";
import { buildShellProps } from "./model/shellProps";
import { createTimeStore, TimeProvider } from "./model/timeStore";
import { useEditorSession } from "./hooks/doc/useEditorSession";
import { useEditorCallbacks } from "./hooks/input/useEditorCallbacks";
import { useEditorKeymap } from "./hooks/input/useEditorKeymap";
import { useMoveModeGuard } from "./hooks/input/useMoveModeGuard";
import { useArrangeMode } from "./hooks/input/useArrangeMode";
import { keyJobs } from "./hooks/input/keyJobs";
import { useEditorModals } from "./hooks/input/useEditorModals";
import { usePicking } from "./hooks/input/usePicking";
import { usePicks } from "./hooks/input/usePicks";
import { useObjects } from "./hooks/doc/useObjects";
import { useEditing } from "./hooks/edits/useEditing";
import { Timeline } from "./timeline/Timeline";
import "./editor.css";
import { StageNotice } from "./stage/StageNotice";

export function Editor({ folder, onClose }: { folder: string; onClose: () => void }) {
  const [time] = useState(createTimeStore);
  const [aimOn, setAimOn] = useState(false);
  const [vidDurMs, setVidDurMs] = useState(0);
  const [quality, setQuality] = useState(DEFAULT_PROXY_HEIGHT);
  const [muted, setMuted] = useState(false);
  const [volume, setVolume] = useState(100);
  const camDraftRef = useRef<CamPose | null>(null);
  const viewMode = useViewMode();

  const session = useEditorSession(folder, quality, vidDurMs);
  const { doc, dur, applyOp, setPlaying, exportState } = session;
  const ui = doc?.settings.ui;
  useEffect(() => {
    if (ui) applyProjectUi(ui);
  }, [ui]);
  const picks = usePicks(doc);
  const { sel, setSel } = picks;

  const { moveMode, requestMoveMode, moveOffDialog, moveOffOpen } = useMoveModeGuard(
    doc,
    applyOp,
    camDraftRef,
  );
  const selZoom = doc?.zooms.find((z) => z.id === sel);
  const aimPoint = useMemo(() => zoomTargetPoint(selZoom?.target), [selZoom]);
  const trimRange = resolveTrim(doc?.trim ?? { in_ms: 0, out_ms: 0 }, dur);
  const trimRangeRef = useRef(trimRange);
  trimRangeRef.current = trimRange;

  const cb = useEditorCallbacks({
    applyOp,
    sel,
    dur,
    time,
    trimRangeRef,
    setPlaying,
    setAimOn,
    setMuted,
    requestMoveMode,
  });
  const arrange = useArrangeMode(doc, sel, { setSel, timeMsRef: time.ref, onSeek: cb.onSeek });
  const aimMode = aimOn && !moveMode && !arrange.arrangeOn && !!aimPoint;
  const objects = useObjects(folder, doc);
  const picking = usePicking({
    folder,
    doc,
    sel,
    now: time.get,
    onSeek: cb.onSeek,
    onStill: () => setPlaying(false),
    applyOp,
  });
  const editing = useEditing({ folder, session, picks, time, onSeek: cb.onSeek });
  const modals = useEditorModals(moveOffOpen);
  useEditorKeymap(
    keyJobs({
      editing,
      picks,
      dur,
      timeRef: time.ref,
      onSeek: cb.onSeek,
      onPlayToggle: cb.onPlayToggle,
      onOverlay: modals.toggleShortcuts,
      setAimOn,
      escOwned: arrange.arrangeOn || !!picking.pick,
    }),
    { hasSel: picks.picks.length > 0, modalOpen: modals.modalOpen, shortcutsOpen: modals.shortcutsOpen },
  );

  if (!doc)
    return (
      <div className="editor">
        {session.notice ? (
          <StageNotice {...session.notice} />
        ) : (
          <div className="e-loading">Opening your recording</div>
        )}
      </div>
    );

  const p = buildShellProps({
    folder,
    doc,
    session,
    cb,
    arrange,
    editing,
    view: {
      sel,
      picks,
      objects,
      picking,
      muted,
      volume,
      setVolume,
      quality,
      setQuality,
      aimMode,
      aimPoint,
      setAimOn,
      moveMode,
      camDraftRef,
      timeMsRef: time.ref,
      onDuration: setVidDurMs,
      openAi: modals.openAi,
    },
  });

  return (
    <TimeProvider value={time}>
      <EditorShell
        p={p}
        top={
          <TopBar
            name={folder.split(/[\\/]/).pop() ?? "Recording"}
            onBack={onClose}
            onUndo={() => void session.undo()}
            onRedo={() => void session.redo()}
            canUndo={session.canUndo}
            canRedo={session.canRedo}
            aspect={doc.aspect}
            onAspect={cb.onAspect}
            locked={p.aspectLocked}
            onSettings={modals.openSettings}
            more={() =>
              moreMenu({
                view: viewMode,
                quality,
                setQuality,
                muted,
                onMute: cb.onMuteToggle,
                volume,
                setVolume,
                openShortcuts: modals.toggleShortcuts,
              })
            }
          >
            <ExportButton folder={folder} state={exportState} />
          </TopBar>
        }
        low={(grip) => <Timeline p={p} grip={grip} />}
      >
        {moveOffDialog}
        <EditorDialogs
          settings={doc.settings}
          onSaveSettings={session.saveDocSettings}
          onApplyMotion={() => void applyOp({ op: "apply_motion_default" })}
          {...modals.dialog}
        />
      </EditorShell>
    </TimeProvider>
  );
}
