import { Stage } from "../stage/Stage";
import { Toast } from "./dialogs/Toast";
import { useMenu } from "../menu/MenuHost";
import type { MenuPoint } from "../menu/types";
import { pictureMenu } from "../stage/pick/pictureMenu";
import type { PicturePress } from "../stage/pick/thingAt";
import { useTimeMs } from "../model/timeStore";
import type { ShellProps } from "./shellProps";

export function ShellStage({ p }: { p: ShellProps }) {
  const timeMs = useTimeMs();
  const menu = useMenu();
  const { pick, openSection } = p.picks;
  const onPress = ({ hit }: PicturePress) => {
    pick(hit.id ? [hit.id] : [], "stage");
    if (hit.camera) openSection("camera");
  };
  const onMenu = (press: PicturePress, at: MenuPoint) => {
    onPress(press);
    menu.open(at, pictureMenu(p, press, at));
  };
  return (
    <div className="e-view">
      <Stage
        folder={p.folder}
        src={p.srcUrl}
        webcamSrc={p.webcamSrc}
        track={p.track}
        layout={p.layout}
        layoutPresets={p.layoutPresets}
        layoutSegs={p.outDoc.layout}
        cameraMoves={p.outDoc.camera_moves}
        zooms={p.outDoc.zooms}
        zoomSettings={p.doc.settings.zoom}
        clicks={p.clicks}
        bg={p.bg}
        map={p.map}
        clips={p.doc.clips}
        motionEasing={p.doc.settings.motion.easing}
        cursorSprites={p.cursorSpr}
        cursorKinds={p.cursorKnd}
        cursorLayer={p.cursorLyr}
        osCursorInVideo={p.osCursor}
        cursor={p.doc.settings.cursor}
        effects={p.outDoc.effects}
        looks={p.outDoc.looks}
        clickfx={p.doc.settings.clickfx}
        grade={p.doc.settings.grade}
        light={p.doc.settings.light}
        captions={p.outDoc.captions}
        texts={p.outDoc.texts}
        capStyle={p.doc.settings.captions}
        accent={p.doc.settings.ui.accent}
        audioSrc={p.audioUrl}
        filmSrc={p.film.url}
        muted={p.muted}
        volume={p.volume / 100}
        timeMs={timeMs}
        playing={p.playing}
        moveMode={p.moveMode}
        aimPoint={p.aimPoint}
        aimMode={p.aimMode}
        arrangeSeg={p.arrangeSeg}
        sel={p.sel}
        outline={p.plan.outline}
        picking={p.picking}
        found={p.objects.found.join(" ")}
        camDraftRef={p.camDraftRef}
        onTime={p.onTime}
        onSeek={p.onSeek}
        onDuration={p.onDuration}
        onPress={onPress}
        onMenu={onMenu}
        onAimAt={p.aimAt}
        onApply={p.applyOp}
        onWords={p.focusWords}
        onRetryMedia={p.retryMedia}
        notice={p.notice}
      />
      <div className="e-toasts">
        <Toast msg={p.toast} onDone={p.dismissToast} />
      </div>
    </div>
  );
}
