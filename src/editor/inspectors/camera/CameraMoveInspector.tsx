import { SLIDERS } from "../../../hud/preferences/appearanceFields";
import type { CameraMove } from "../../../shared/edit";
import { Cards, Disclosure, Item, Slider, TimeField } from "../../controls/Controls";
import { MotionField } from "../../motion/MotionField";
import { choice, pct, type ItemProps, type PatchOf } from "../parts/item";
import { CAM_SHAPES, camGraphInput } from "./cameraMoveModel";

export function CameraMoveInspector({
  move,
  moves,
  dur,
  ids,
  onApply,
}: Omit<ItemProps, "room"> & { move: CameraMove; moves: readonly CameraMove[]; dur: number }) {
  const upd = (patch: PatchOf<"update_camera_move">) =>
    void onApply({ op: "update_camera_move", id: move.id, ...patch });
  const one = ids.length < 2;
  const share = (key: "x" | "y" | "size", label: string, least = 0) => (
    <Slider
      min={least}
      max={100}
      step={1}
      value={Math.round(move[key] * 100)}
      onChange={(v) => upd({ [key]: v / 100 })}
      label={label}
      formatValue={pct}
    />
  );
  return (
    <>
      <Item>
        {share("size", "Size", Math.round(SLIDERS.cam_size.min * 100))}
        {one && share("x", "Across")}
        {one && share("y", "Down")}
      </Item>
      <Item>
        <Cards
          label="Shape"
          cols={4}
          options={CAM_SHAPES.map((s) => ({ ...s, art: <i className={`e-cam-form form-${s.value}`} /> }))}
          value={move.shape}
          onChange={choice(ids, move.shape, (shape) => upd({ shape }))}
        />
      </Item>
      <Item>
        <Disclosure id="cam-move">
          <MotionField
            input={camGraphInput(move, moves)}
            easing={move.easing}
            retimeable={false}
            onPatch={(p) => {
              if (p.easing !== undefined) upd({ easing: p.easing });
            }}
          />
          {move.shape === "rounded" && (
            <Slider
              min={0}
              max={Math.round(SLIDERS.cam_radius.max * 100)}
              step={1}
              value={Math.round(move.roundness * 100)}
              onChange={(v) => upd({ roundness: v / 100 })}
              label="Corners"
              formatValue={pct}
            />
          )}
          {one && (
            <TimeField
              label="Gets there at"
              value={move.t_ms}
              onChange={(ms) => upd({ t_ms: Math.min(dur, Math.max(0, ms)) })}
            />
          )}
        </Disclosure>
      </Item>
    </>
  );
}
