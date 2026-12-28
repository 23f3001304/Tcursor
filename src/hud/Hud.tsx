import { useRef, useState } from "react";
import { MotionConfig, motion } from "motion/react";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { Backdrop } from "../editor/shell/Backdrop";
import { IdleCard } from "./card/IdleCard";
import { sheetSize, useViews } from "./card/useViews";
import { useSources } from "./devices/useSources";
import { useWebcamPreview } from "./devices/useWebcamPreview";
import { useRecordingFlow } from "./flow/useRecordingFlow";
import { useSourceSwitch } from "./flow/useSourceSwitch";
import { useWebcamRecorder } from "./flow/useWebcamRecorder";
import { Asks } from "../shared/asks/Asks";
import { DemoPage } from "./demo/DemoPage";
import { HomePage } from "./home/HomePage";
import { deviceMenu, deviceNote } from "./home/sources";
import { useExportProgress } from "./home/useExportProgress";
import { RecordingsPage } from "./pages/RecordingsPage";
import { ScreensPage } from "./pages/ScreensPage";
import { useOpener } from "./pages/useOpener";
import { useRescued } from "./pages/useRescued";
import { RedGlide, useRedGlide } from "./parts/RedGlide";
import { StateSwap } from "./parts/StateSwap";
import { lightOf, usePaper } from "./preview/pictures/paper";
import { SettingsPage } from "./settings/SettingsPage";
import { useHudSettings } from "./settings/useHudSettings";
import { SourceSheet } from "./take/SourceSheet";
import { TakeBar } from "./take/pill/TakeBar";
import { useAudioLevels } from "./take/useAudioLevels";
import { useRecordingTimer } from "./take/useRecordingTimer";
import { SIZE_VARS, hudSize } from "./window/hudSize";
import { useHudWindow } from "./window/useHudWindow";

export function Hud({ onEdit }: { onEdit?: (folder: string) => Promise<void> }) {
  const source = useSources();
  const { choices, choose, targets, mics, cameras, screenId, micId, camId, camOn, micOn } = source;
  const { settings, save, reload } = useHudSettings();
  const paper = usePaper(settings?.background);
  const stream = useRef<() => MediaStream | null>(() => null);
  const lastFolder = useRef("");
  const opener = useOpener(onEdit);
  const exp = useExportProgress(lastFolder);
  const [camErr, setCamErr] = useState<string | null>(null);
  const webcam = useWebcamRecorder(setCamErr);

  const flow = useRecordingFlow({
    micOn,
    micId,
    displayId: screenId,
    sysOn: choices.sysOn,
    gameMode: choices.compat,
    camOn,
    camStream: () => stream.current(),
    webcam,
    onEdit,
    lastFolderRef: lastFolder,
  });
  const { recording, paused, saving } = flow;
  const { page, setPage, sources, setSources } = useViews(recording);
  const rescued = useRescued(opener.open, () => setPage("recordings"));
  const cam = useWebcamPreview(source.camWanted, camOn && !saving);
  stream.current = cam.stream;
  if (cam.on !== source.camLive) source.setCamLive(cam.on);
  const elapsed = useRecordingTimer(recording, paused);
  const audio = useAudioLevels(recording && !paused && (micOn || choices.sysOn));
  const change = useSourceSwitch({
    recording,
    camOn,
    micOn,
    camId,
    camStream: () => stream.current(),
    webcam,
    setCamId: (id) => choose({ cam: id }),
    setMicId: (id) => choose({ mic: id }),
    setDisplayId: (id) => choose({ screen: id }),
  });

  const warn = flow.err ?? change.err ?? camErr;
  const sheet = sources !== null && !saving ? sources : null;
  const take = flow.phase !== "idle";
  const glass = useHudWindow(hudSize(take ? "take" : "idle", sheetSize(sheet)).height);
  const redGlides = useRedGlide(flow.phase, glass);

  const win = getCurrentWindow();
  const close = async () => {
    await flow.stopForClose();
    void win.close();
  };
  const dismiss = () => {
    setCamErr(null);
    flow.clearErr();
    change.clearErr();
    exp.clearExportErr();
    opener.clearErr();
    rescued.clear();
  };
  const problem = warn ?? exp.exportErr ?? opener.err;
  const pick = (screen: string) => {
    choose({ screen });
    setPage("home");
  };
  const during = (run: Promise<void>) => {
    setSources(null);
    void run;
  };

  return (
    <MotionConfig reducedMotion="user">
      <motion.div
        className={`hud${take ? " as-take" : ""}${sheet ? " has-sheet" : ""}${redGlides ? " red-glides" : ""}`}
        style={{ ...SIZE_VARS, height: glass }}
      >
        <Backdrop url={lightOf(paper)} />
        <StateSwap
          take={take}
          pill={
            <>
              <TakeBar
                starting={flow.phase === "starting"}
                paused={paused}
                saving={saving}
                savePct={flow.savePct}
                elapsed={elapsed}
                err={warn}
                micOn={micOn}
                sysOn={choices.sysOn}
                live={audio.live}
                read={audio.read}
                camRef={cam.ref}
                camOn={camOn}
                camLive={cam.on}
                toggle={flow.toggle}
                togglePause={flow.togglePause}
                sources={sheet !== null}
                onSources={() => {
                  change.clearErr();
                  if (!sheet) source.findTargets();
                  setSources(sheet ? null : "rows");
                }}
              />
              {sheet && (
                <SourceSheet
                  view={sheet}
                  onView={setSources}
                  targets={targets}
                  screenId={screenId}
                  onScreen={(id) => during(change.switchDisplay(id))}
                  camera={deviceMenu(cameras, camId, (id) => during(change.switchCamera(id)))}
                  camNote={deviceNote(cameras, camId, "No camera found")}
                  mic={deviceMenu(mics, micId, (id) => during(change.switchMic(id)))}
                  micNote={deviceNote(mics, micId, "No microphone found")}
                />
              )}
            </>
          }
          idle={
            <IdleCard
              page={page}
              onPage={(to) => {
                if (to === "settings") reload();
                setPage(to);
              }}
              note={problem ? { text: problem } : rescued.note}
              onDismiss={dismiss}
              onMinimize={() => void win.minimize()}
              onClose={() => void close()}
            >
              {page === "home" && (
                <HomePage
                  {...source}
                  cam={cam}
                  look={settings?.appearance.screen}
                  paper={paper}
                  exporting={exp.exporting ? exp.pct : null}
                  onScreens={() => setPage("screens")}
                  onRecord={() => void flow.toggle()}
                />
              )}
              {page === "screens" && (
                <ScreensPage {...source} value={screenId} onRefresh={source.findTargets} onPick={pick} />
              )}
              {page === "recordings" && <RecordingsPage onOpen={opener.open} onBrowse={opener.browse} />}
              {page === "demo" && <DemoPage {...source} onDone={opener.open} />}
              {page === "settings" && settings && (
                <SettingsPage
                  settings={settings}
                  onSave={save}
                  compat={choices.compat}
                  onCompat={(compat) => choose({ compat })}
                  paper={paper}
                />
              )}
            </IdleCard>
          }
        />
        {redGlides && <RedGlide glass={glass} />}
        {!take && <Asks />}
      </motion.div>
    </MotionConfig>
  );
}
