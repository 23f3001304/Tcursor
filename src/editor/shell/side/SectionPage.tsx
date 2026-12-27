import { CameraPanel } from "../../panels/camera/CameraPanel";
import { BackgroundPanel } from "../../panels/background/BackgroundPanel";
import { CaptionsPanel } from "../../panels/captions/CaptionsPanel";
import { EffectsPanel } from "../../panels/effects/EffectsPanel";
import { ClickLookRow, WavesRow } from "../../panels/effects/pages/LookRows";
import { GraphicsPanel } from "../../panels/graphics/GraphicsPanel";
import { LayoutPanel } from "../../panels/layout/LayoutPanel";
import { CursorPanel } from "../../panels/cursor/CursorPanel";
import { SoundPanel } from "../../panels/sound/SoundPanel";
import type { ShellProps } from "../shellProps";
import type { Section } from "./sections";
import "../../panels/pages.css";

export function SectionPage({
  p,
  section,
  wallpaper,
}: {
  p: ShellProps;
  section: Section;
  wallpaper: string;
}) {
  const { doc, saveDocSettings } = p;
  const set = doc.settings;
  switch (section) {
    case "background":
      return (
        <BackgroundPanel
          folder={p.folder}
          doc={doc}
          wallpaper={wallpaper}
          waves={<WavesRow p={p} />}
          webcam={p.hasWebcam}
          onSaveSettings={saveDocSettings}
        />
      );
    case "effects":
      return <EffectsPanel p={p} picture={wallpaper} />;
    case "graphics":
      return <GraphicsPanel p={p} />;
    case "layout":
      return (
        <LayoutPanel
          doc={doc}
          presets={p.layoutPresets}
          hasWebcam={p.hasWebcam}
          edits={p.edits}
          line={p.line.current}
          dur={p.dur}
          applyOp={p.applyOp}
          pick={p.picks.pick}
          onSaveSettings={saveDocSettings}
        />
      );
    case "cursor":
      return (
        <CursorPanel
          settings={set.cursor}
          clicks={set.clickfx}
          wallpaper={wallpaper}
          clickLook={<ClickLookRow p={p} />}
          recordedWithoutCursor={!p.osCursor && p.cursorLyr === null}
          onChange={(cursor) => saveDocSettings({ ...set, cursor })}
          onClicks={(clickfx) => saveDocSettings({ ...set, clickfx })}
        />
      );
    case "camera":
      return (
        <CameraPanel
          doc={doc}
          onSaveSettings={saveDocSettings}
          applyOp={p.applyOp}
          moveMode={p.moveMode}
          onMoveModeChange={p.onMoveMode}
          camDraftRef={p.camDraftRef}
        />
      );
    case "captions":
      return (
        <CaptionsPanel
          asr={p.captions}
          doc={doc}
          applyOp={p.applyOp}
          saveDocSettings={saveDocSettings}
          sel={p.sel}
          onSeek={p.onSeek}
          onSel={(id) => p.picks.pick(id ? [id] : [], "list")}
        />
      );
    case "sound":
      return (
        <SoundPanel settings={set} mic={!!p.sound.mic} system={!!p.sound.system} onChange={saveDocSettings} />
      );
  }
}
