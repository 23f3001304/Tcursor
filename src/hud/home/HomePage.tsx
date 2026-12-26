import type { RefCallback } from "react";
import type { Choices } from "../devices/choices";
import type { AudioInfo, DisplayInfo } from "../devices/selectDevices";
import type { CameraInfo } from "../devices/useDevices";
import { SourceRow } from "../parts/SourceRow";
import { DEFAULT_APPEARANCE } from "../preferences/appearanceFields";
import { Frame } from "../preview/Frame";
import { usePicture } from "../preview/pictures/usePicture";
import type { ModeAppearance } from "../settings/settings";
import { RecordButton } from "./RecordButton";
import { SOURCE_ICONS, deviceMenu, deviceNote, targetWords } from "./sources";

const PICTURE_W = 640;

export function HomePage({
  targets,
  screenId,
  mics,
  micId,
  cameras,
  camId,
  cam,
  choices,
  choose,
  look,
  paper,
  exporting,
  onScreens,
  onRecord,
}: {
  targets: DisplayInfo[];
  screenId: string | null;
  mics: AudioInfo[] | null;
  micId: string | null;
  cameras: CameraInfo[] | null;
  camId: string | null;
  cam: { ref: RefCallback<HTMLVideoElement>; on: boolean; failed: boolean };
  choices: Choices;
  choose: (patch: Partial<Choices>) => void;
  look: ModeAppearance | undefined;
  paper: string;
  exporting: number | null;
  onScreens: () => void;
  onRecord: () => void;
}) {
  const picture = usePicture(screenId, PICTURE_W, true);
  const target = targetWords(targets, screenId);
  const camNote =
    choices.camOn && cam.failed && cameras?.length
      ? "No picture. Is it in use elsewhere?"
      : deviceNote(cameras, camId, "No camera found");
  return (
    <div className="h-home">
      <Frame
        mode="screen"
        ma={look ?? DEFAULT_APPEARANCE.screen}
        paper={paper}
        picture={picture}
        cam={cam.on && <video ref={cam.ref} autoPlay muted playsInline />}
      />
      <div className="h-list">
        <SourceRow
          hue="blue"
          icon={target.window ? SOURCE_ICONS.window : SOURCE_ICONS.screen}
          name={target.name}
          note={target.note}
          onOpen={onScreens}
        />
        <SourceRow
          hue="green"
          icon={SOURCE_ICONS.camera}
          name="Camera"
          note={camNote}
          menu={deviceMenu(cameras, camId, (id) => choose({ cam: id }))}
          on={choices.camOn && cameras?.length !== 0}
          onSwitch={cameras?.length ? (camOn) => choose({ camOn }) : undefined}
        />
        <SourceRow
          hue="cyan"
          icon={SOURCE_ICONS.mic}
          name="Microphone"
          note={deviceNote(mics, micId, "No microphone found")}
          menu={deviceMenu(mics, micId, (id) => choose({ mic: id }))}
          on={choices.micOn && mics?.length !== 0}
          onSwitch={mics?.length ? (micOn) => choose({ micOn }) : undefined}
        />
        <SourceRow
          hue="amber"
          icon={SOURCE_ICONS.sound}
          name="Computer sound"
          note="What you hear while recording"
          on={choices.sysOn}
          onSwitch={(sysOn) => choose({ sysOn })}
        />
      </div>
      <RecordButton exporting={exporting} onClick={onRecord} />
    </div>
  );
}
