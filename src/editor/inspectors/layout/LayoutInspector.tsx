import type { LayoutSeg } from "../../../shared/edit";
import type { LayoutPresets } from "../../../shared/ipc";
import { Disclosure, Item, SwitchRow } from "../../controls/Controls";
import { MotionField } from "../../motion/MotionField";
import { poseOfRect, setArrangementOp, VISIBLE_ALPHA, type PanelKind } from "../../stage/arrange/arrangeMath";
import { resolvedPanelsFor } from "../../timeline/model/layoutTrack";
import { applyEach, choice, type ItemProps, type PatchOf } from "../parts/item";
import { Seconds } from "../parts/Seconds";
import { Times } from "../parts/Times";
import { LayoutCards } from "./LayoutCards";
import { layoutGraphInput, layoutOps, pickedLayout } from "./layoutModel";

const PANELS: { id: PanelKind; label: string }[] = [
  { id: "screen", label: "Show the screen" },
  { id: "cam", label: "Show the camera" },
];
const LONGEST_MS = 2000;

export function LayoutInspector({
  seg,
  segs,
  presets,
  arrangeOn,
  onArrange,
  ids,
  room,
  onApply,
}: ItemProps & {
  seg: LayoutSeg;
  segs: readonly LayoutSeg[];
  presets: LayoutPresets | null;
  arrangeOn: boolean;
  onArrange: () => void;
}) {
  const upd = (patch: PatchOf<"update_layout_seg">) =>
    void onApply({ op: "update_layout_seg", id: seg.id, ...patch });
  const panels = presets && resolvedPanelsFor(seg, presets);
  const shown = (k: PanelKind) => !panels || panels[k].alpha > VISIBLE_ALPHA;
  const now = pickedLayout(seg, presets);
  return (
    <>
      <Item>
        <LayoutCards
          value={now}
          presets={presets}
          onChange={choice<typeof now>(
            ids,
            now,
            (layout) => layout && applyEach(ids, onApply, (id) => layoutOps(id, layout)),
          )}
          onOwn={ids.length < 2 && !arrangeOn ? onArrange : undefined}
        />
        {arrangeOn && ids.length < 2 && (
          <p>To arrange it yourself, drag the screen or the camera on the picture.</p>
        )}
      </Item>
      <Item>
        <Disclosure id="layout">
          <MotionField
            input={layoutGraphInput(seg, segs)}
            easing={seg.easing}
            easingOut={seg.easing_out}
            onPatch={(p) =>
              upd({
                easing: p.easing,
                easing_out: p.easing_out,
                transition_ms: p.inMs,
                transition_out_ms: p.outMs,
              })
            }
          />
          <Seconds
            label="Arrives in"
            max={LONGEST_MS}
            ms={seg.transition_ms}
            onChange={(transition_ms) => upd({ transition_ms })}
          />
          <Seconds
            label="Leaves in"
            max={LONGEST_MS}
            ms={seg.transition_out_ms}
            onChange={(transition_out_ms) => upd({ transition_out_ms })}
          />
          {panels &&
            PANELS.map(({ id, label }) => {
              const last = shown(id) && !shown(id === "screen" ? "cam" : "screen");
              return (
                <SwitchRow
                  key={id}
                  label={label}
                  on={shown(id)}
                  disabled={last}
                  title={last ? "One of the two has to stay" : undefined}
                  onChange={(on) =>
                    void onApply(setArrangementOp(seg, panels, id, on ? poseOfRect(panels[id].rect) : null))
                  }
                />
              );
            })}
          <Times
            s={seg.start_ms}
            e={seg.end_ms}
            room={room}
            onStart={(start_ms) => upd({ start_ms })}
            onEnd={(end_ms) => upd({ end_ms })}
          />
        </Disclosure>
      </Item>
    </>
  );
}
