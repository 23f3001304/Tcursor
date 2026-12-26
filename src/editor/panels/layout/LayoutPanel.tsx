import type { EditDoc, EditOp } from "../../../shared/edit";
import type { LayoutPresets } from "../../../shared/ipc";
import type { ModeAppearance } from "../../../hud/settings/settings";
import { MODE_SLIDERS, SLIDERS, pct, type Knob } from "../../../hud/preferences/appearanceFields";
import { Btn, Item, Slider } from "../../controls/Controls";
import type { Edits } from "../../hooks/edits/makeEdits";
import { LayoutCards } from "../../inspectors/layout/LayoutCards";
import { LayoutPicture } from "../../inspectors/layout/LayoutPicture";
import { boxesFor, layoutOps, type LayoutChoice } from "../../inspectors/layout/layoutModel";
import { LAYOUT_NAMES } from "../../model/layoutNames";
import { useTimeOf, useTimeStore } from "../../model/timeStore";
import { oneOp } from "../../timeline/model/blockOps";
import { Pulled } from "../../timeline/add/Pulled";
import { useCarry } from "../../timeline/add/useCarry";
import type { Engine } from "../../timeline/engine/Engine";
import { layoutOver } from "../../timeline/model/layoutTrack";
import { room } from "../../timeline/model/place";
import { layoutThing } from "../../timeline/model/things";
import { layoutAtPlayhead, resetLayout } from "./layoutPresets";
import { LooksList } from "./LooksList";

const NAMES: Partial<Record<Knob, string>> = {
  screen_size: "Screen size",
  cam_size: "Camera size",
  pad: "Padding",
  screen_radius: "Corners",
};

export function LayoutPanel({
  doc,
  presets,
  hasWebcam,
  edits,
  line,
  dur,
  applyOp,
  pick,
  onSaveSettings,
}: {
  doc: EditDoc;
  presets: LayoutPresets | null;
  hasWebcam: boolean;
  edits: Edits;
  line: Engine | null;
  dur: number;
  applyOp: (op: EditOp) => Promise<EditDoc | null>;
  pick: (ids: string[]) => void;
  onSaveSettings: (s: EditDoc["settings"]) => void;
}) {
  const time = useTimeStore();
  const mode = useTimeOf((ms) => layoutAtPlayhead(doc.layout, ms));
  const app = doc.settings.appearance;
  const ma = app[mode];
  const save = (appearance: typeof app) => onSaveSettings({ ...doc.settings, appearance });
  const set = (patch: Partial<ModeAppearance>) => save({ ...app, [mode]: { ...ma, ...patch } });

  const use = async (layout: LayoutChoice | null) => {
    const ms = time.get();
    const seg = layoutOver(doc.layout, ms);
    if (seg) {
      const op = layout && oneOp(layoutOps(seg.id, layout));
      if (op) await applyOp(op);
      if (!layout) pick([seg.id]);
    } else if (layout !== "screen") {
      const spans = doc.layout.map((l) => ({ s: l.start_ms, e: l.end_ms }));
      await edits.place(layoutThing(layout ?? "screen"), { ...room({ s: ms, e: ms }, spans, dur), row: 0 });
    }
  };
  const carry = useCarry(line, (thing, spot) => void edits.place(thing, spot));
  const knobs = (list: Knob[]) =>
    list
      .filter((k) => MODE_SLIDERS[mode].includes(k) && (hasWebcam || k !== "cam_size"))
      .map((k) => (
        <Slider
          key={k}
          min={SLIDERS[k].min}
          max={SLIDERS[k].max}
          step={SLIDERS[k].step}
          value={ma[k]}
          onChange={(v) => set({ [k]: v })}
          label={NAMES[k]}
          formatValue={k === "screen_radius" ? (v) => String(Math.round(v * 1000)) : pct}
        />
      ));
  return (
    <>
      {hasWebcam && (
        <Item>
          <LayoutCards
            value={mode}
            presets={presets}
            onChange={(v) => void use(v)}
            onOwn={() => void use(null)}
            grip={(v) => carry.bind(layoutThing(v))}
          />
          <p>Click to use, or drag onto the timeline.</p>
          <Pulled carry={carry} art={(t) => <LayoutPicture boxes={boxesFor(t.layout!, presets)} />} />
        </Item>
      )}
      <Item>
        <h3>{hasWebcam ? `Every "${LAYOUT_NAMES[mode]}" part` : "Screen"}</h3>
        {knobs(["screen_size", "cam_size", "pad", "screen_radius"])}
        <Btn kind="soft" onClick={() => save(resetLayout(app, mode))}>
          Reset these sizes
        </Btn>
      </Item>
      <Item>
        <LooksList appearance={app} onApply={save} />
      </Item>
    </>
  );
}
