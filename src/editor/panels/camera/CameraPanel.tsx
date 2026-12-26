import type { RefObject } from "react";
import type { CamMoveShape, EditDoc, EditOp } from "../../../shared/edit";
import type { ModeAppearance } from "../../../hud/settings/settings";
import { CORNERS, MODE_HAS_CORNER, SHAPES, SLIDERS, pct } from "../../../hud/preferences/appearanceFields";
import { Btn, Cards, Disclosure, Item, Segmented, Slider, SwitchRow } from "../../controls/Controls";
import { LAYOUT_NAMES } from "../../model/layoutNames";
import { useTimeOf } from "../../model/timeStore";
import type { CamPose } from "../../stage/camera/cameraMoves";
import { layoutAtPlayhead, resetLayout } from "../layout/layoutPresets";
import { CameraRing, CameraTuning } from "./CameraTuning";
import { useSpot } from "./useSpot";

const PLACES = CORNERS.map(([value]) => ({
  value,
  label: value.replace("_", " ").replace(/^./, (c) => c.toUpperCase()),
  art: <i className={`e-corner c-${value}`} />,
}));
const STILL_SHAPES = SHAPES.map(([value, label]) => ({ value, label: value === "rect" ? "Square" : label }));
const MOVING_SHAPES: { value: CamMoveShape; label: string }[] = [
  { value: "layout", label: "Same" },
  ...STILL_SHAPES,
];

export function CameraPanel({
  doc,
  onSaveSettings,
  applyOp,
  moveMode,
  onMoveModeChange,
  camDraftRef,
}: {
  doc: EditDoc;
  onSaveSettings: (s: EditDoc["settings"]) => void;
  applyOp: (op: EditOp) => Promise<EditDoc | null>;
  moveMode: boolean;
  onMoveModeChange: (v: boolean) => void;
  camDraftRef: RefObject<CamPose | null>;
}) {
  const mode = useTimeOf((ms) => layoutAtPlayhead(doc.layout, ms));
  const app = doc.settings.appearance;
  const ma = app[mode];
  const save = (appearance: typeof app) => onSaveSettings({ ...doc.settings, appearance });
  const set = (patch: Partial<ModeAppearance>) => save({ ...app, [mode]: { ...ma, ...patch } });
  const spot = useSpot(doc, camDraftRef, ma.cam_size, applyOp);
  const here = useTimeOf((ms) => spot.read(ms).here);
  const size = useTimeOf((ms) => (moveMode ? spot.read(ms).size : ma.cam_size));
  const shape = useTimeOf((ms) => spot.read(ms).shape);
  if (mode === "screen_only")
    return (
      <Item>
        <p>The camera is hidden in this part of the video. Move the playhead to a part that shows it.</p>
      </Item>
    );
  return (
    <>
      <Item>
        {mode !== "screen" && <p>These change every &quot;{LAYOUT_NAMES[mode]}&quot; part.</p>}
        <SwitchRow
          label="Move it by hand"
          hint="Drag the camera on the picture"
          on={moveMode}
          onChange={onMoveModeChange}
        />
        {moveMode && (
          <Btn kind="soft" onClick={spot.keep}>
            {here ? "Update this spot" : "Keep it here from now on"}
          </Btn>
        )}
      </Item>
      <Item>
        {!moveMode && MODE_HAS_CORNER[mode] && (
          <Cards
            label="Corner"
            bare
            cols={4}
            options={PLACES}
            value={ma.cam_corner}
            onChange={(cam_corner) => set({ cam_corner })}
          />
        )}
        {moveMode ? (
          <Segmented
            value={shape}
            options={MOVING_SHAPES}
            onChange={(v) => spot.change({ shape: v })}
            ariaLabel="Shape here"
          />
        ) : (
          <Segmented
            value={ma.cam_shape}
            options={STILL_SHAPES}
            onChange={(cam_shape) => set({ cam_shape })}
            ariaLabel="Shape"
          />
        )}
        <Slider
          min={SLIDERS.cam_size.min}
          max={SLIDERS.cam_size.max}
          step={SLIDERS.cam_size.step}
          value={size}
          onChange={(v) => (moveMode ? spot.change({ size: v }) : set({ cam_size: v }))}
          label="Size"
          formatValue={pct}
        />
        {!moveMode && ma.cam_shape === "rounded" && (
          <Slider
            min={SLIDERS.cam_radius.min}
            max={SLIDERS.cam_radius.max}
            step={SLIDERS.cam_radius.step}
            value={ma.cam_radius}
            onChange={(cam_radius) => set({ cam_radius })}
            label="Roundness"
            formatValue={pct}
          />
        )}
      </Item>
      <Item>
        <CameraRing ma={ma} set={set} />
      </Item>
      <Item>
        <Disclosure id="camera" start>
          <CameraTuning
            mode={mode}
            ma={ma}
            set={set}
            zoom={doc.settings.zoom}
            setZoom={(patch) => onSaveSettings({ ...doc.settings, zoom: { ...doc.settings.zoom, ...patch } })}
          />
          <Btn kind="soft" onClick={() => save(resetLayout(app, mode))}>
            Reset camera
          </Btn>
        </Disclosure>
      </Item>
    </>
  );
}
