import type { RefObject } from "react";
import { IconCrosshair } from "@tabler/icons-react";
import type { Zoom } from "../../../shared/edit";
import { Btn, Cards, Disclosure, Item, Segmented, Slider } from "../../controls/Controls";
import { choice, type ItemProps, type PatchOf } from "../parts/item";
import { MOVEMENTS, movementOf, movementPatch, movementPath, type Pace } from "./movement";
import { matchOps, targetForMode, targetMode, zoomScopedSeekMs, type TargetMode } from "./zoomModel";
import { ZoomTuning } from "./ZoomTuning";

const LOOK_AT: { value: TargetMode; label: string }[] = [
  { value: "cursor", label: "Follow cursor" },
  { value: "spot", label: "One spot" },
];

export function ZoomInspector({
  zoom,
  zooms,
  ids,
  room,
  onApply,
  aimMode,
  moveMode,
  onAimMode,
  timeMsRef,
  onSeek,
  hasWebcam,
}: ItemProps & {
  zoom: Zoom;
  zooms: readonly Zoom[];
  aimMode: boolean;
  moveMode: boolean;
  onAimMode: (on: boolean) => void;
  timeMsRef: RefObject<number>;
  onSeek: (ms: number) => void;
  hasWebcam: boolean;
}) {
  const upd = (patch: PatchOf<"update_zoom">) => void onApply({ op: "update_zoom", id: zoom.id, ...patch });
  const show = () => {
    const at = zoomScopedSeekMs(timeMsRef.current, zoom.start_ms, zoom.end_ms);
    if (at !== null) onSeek(at);
  };
  const one = ids.length < 2;
  const target = targetMode(zoom.target);
  const pace = movementOf(zoom);
  const toMatch = one && zooms.length > 1 ? matchOps(zoom, zooms) : [];
  return (
    <>
      <Item>
        <Slider
          min={1.1}
          max={4}
          step={0.1}
          value={zoom.scale}
          onChange={(scale) => upd({ scale })}
          label="Amount"
          formatValue={(v) => `${v.toFixed(1)}×`}
        />
      </Item>
      <Item>
        <Cards
          label="Movement"
          options={MOVEMENTS.map((m) => ({
            value: m.value,
            label: m.label,
            title: m.title,
            art: (
              <svg className="e-ramp" viewBox="0 0 60 38" aria-hidden="true">
                <path d={movementPath(m)} />
              </svg>
            ),
          }))}
          value={pace}
          onChange={choice<Pace | null>(ids, pace, (v) => v && upd(movementPatch(v)))}
        />
      </Item>
      <Item>
        <Segmented
          value={target}
          options={LOOK_AT}
          onChange={choice(ids, target, (mode) => {
            if (mode === "cursor") onAimMode(false);
            upd({ target: targetForMode(mode, zoom.target) });
            show();
          })}
          ariaLabel="Look at"
        />
        {one && target === "spot" && (
          <Btn
            kind={aimMode ? "solid" : "soft"}
            icon={<IconCrosshair size={16} />}
            pressed={aimMode}
            disabled={moveMode}
            title={moveMode ? "Turn off Move it by hand first" : "Click or drag on the picture"}
            onClick={() => onAimMode(!aimMode)}
          >
            {aimMode ? "Click the picture" : "Aim on the picture"}
          </Btn>
        )}
      </Item>
      {one && zooms.length > 1 && (
        <Item>
          <Btn
            kind="soft"
            disabled={!toMatch.length}
            title="Copies the amount, the movement and the camera to every zoom"
            onClick={() => void onApply({ op: "batch", ops: toMatch })}
          >
            {toMatch.length ? `Make all ${zooms.length} like this` : `All ${zooms.length} zooms match`}
          </Btn>
        </Item>
      )}
      <Item>
        <Disclosure id="zoom">
          <ZoomTuning
            zoom={zoom}
            zooms={zooms}
            room={room}
            upd={upd}
            onCamera={
              hasWebcam
                ? (action) => {
                    void onApply({ op: "set_zoom_cam_action", id: zoom.id, action });
                    show();
                  }
                : undefined
            }
          />
        </Disclosure>
      </Item>
    </>
  );
}
