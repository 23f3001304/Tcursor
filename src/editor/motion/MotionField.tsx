import { springOf } from "../../shared/math/spring";
import { Slider } from "../controls/Controls";
import { bounceOf, springWith } from "./bounce";
import type { GraphInput } from "./graph/graphModel";
import { MotionGraph } from "./graph/MotionGraph";
import { PRESETS, presetOf, presetPatch } from "./presets";
import { CUSTOM, PresetRow } from "./PresetRow";
import type { GraphPatch } from "./graph/graphEdits";

export function MotionField({
  input,
  easing,
  easingOut,
  retimeable = true,
  onPatch,
}: {
  input: GraphInput;
  easing: string;
  easingOut?: string | null;
  retimeable?: boolean;
  onPatch: (patch: GraphPatch) => void;
}) {
  const spring = springOf(easing);
  return (
    <>
      <MotionGraph input={input} onCommit={onPatch} retimeable={retimeable} />
      <PresetRow
        presets={PRESETS}
        value={presetOf(easing, easingOut)}
        onPick={(id) => {
          if (id !== CUSTOM) onPatch(presetPatch(id));
        }}
      />
      {spring && (
        <Slider
          min={0}
          max={100}
          step={1}
          value={Math.round(bounceOf(spring) * 100)}
          onChange={(v) => onPatch({ easing: springWith(v / 100), easing_out: springWith(v / 100) })}
          label="Bounce"
          formatValue={(v) => `${Math.round(v)}%`}
        />
      )}
    </>
  );
}
