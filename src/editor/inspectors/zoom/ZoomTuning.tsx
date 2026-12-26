import type { CamZoomAction, Zoom } from "../../../shared/edit";
import { Picker, SwitchRow } from "../../controls/Controls";
import { MotionField } from "../../motion/MotionField";
import type { Span } from "../../timeline/model/blocks";
import type { PatchOf } from "../parts/item";
import { Seconds } from "../parts/Seconds";
import { Times } from "../parts/Times";
import { CAMERA_ACTIONS, cameraActionId, zoomGraphInput } from "./zoomModel";

export function ZoomTuning({
  zoom,
  zooms,
  room,
  upd,
  onCamera,
}: {
  zoom: Zoom;
  zooms: readonly Zoom[];
  room: Span | null;
  upd: (patch: PatchOf<"update_zoom">) => void;
  onCamera?: (action: CamZoomAction | null) => void;
}) {
  return (
    <>
      <MotionField
        input={zoomGraphInput(zoom, zooms)}
        easing={zoom.easing}
        easingOut={zoom.easing_out}
        onPatch={(p) =>
          upd({ easing: p.easing, easing_out: p.easing_out, zoom_in_ms: p.inMs, zoom_out_ms: p.outMs })
        }
      />
      <Seconds label="Zoom in" ms={zoom.zoom_in_ms} onChange={(zoom_in_ms) => upd({ zoom_in_ms })} />
      <Seconds label="Zoom out" ms={zoom.zoom_out_ms} onChange={(zoom_out_ms) => upd({ zoom_out_ms })} />
      <SwitchRow
        label="Stay while I type"
        title="The zoom ends just after the typing that starts in it"
        on={!!zoom.smart_typing}
        onChange={(smart_typing) => upd({ smart_typing })}
      />
      {onCamera && (
        <Picker
          value={cameraActionId(zoom.cam_action)}
          options={CAMERA_ACTIONS.map((a) => ({ value: a.id, label: a.label, title: a.title }))}
          onChange={(id) => onCamera(CAMERA_ACTIONS.find((a) => a.id === id)!.value)}
          ariaLabel="Camera while zoomed"
        />
      )}
      <Times
        s={zoom.start_ms}
        e={zoom.end_ms}
        room={room}
        onStart={(start_ms) => upd({ start_ms })}
        onEnd={(end_ms) => upd({ end_ms })}
      />
    </>
  );
}
