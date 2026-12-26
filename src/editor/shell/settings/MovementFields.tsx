import { useState } from "react";
import { motion, useReducedMotion } from "motion/react";
import { IconCheck } from "@tabler/icons-react";
import type { MotionSettings } from "../../../hud/settings/settings";
import { Btn, Cards } from "../../controls/Controls";
import { PRESETS, presetOf, presetPatch } from "../../motion/presets";
import { ease } from "../../timeline/model/layoutTrack";

const STEPS = 32;

export function curvePath(easing: string): string {
  const at = (i: number) => `${2 + (i * 52) / STEPS} ${(30 - ease(easing, i / STEPS) * 20).toFixed(1)}`;
  return `M${Array.from({ length: STEPS + 1 }, (_, i) => at(i)).join("L")}`;
}

function Curve({ easing, picked }: { easing: string; picked: boolean }) {
  const still = useReducedMotion();
  return (
    <svg className="e-curve" viewBox="0 0 56 36" aria-hidden>
      <motion.path
        key={String(picked)}
        d={curvePath(easing)}
        initial={picked && !still ? { pathLength: 0 } : false}
        animate={{ pathLength: 1 }}
        transition={{ duration: 0.5, ease: "easeOut" }}
      />
    </svg>
  );
}

export function MovementFields({
  value,
  onChange,
  onApplyToAll,
}: {
  value: MotionSettings;
  onChange: (v: MotionSettings) => void;
  onApplyToAll: () => void;
}) {
  const now = presetOf(value.easing, value.easing_out);
  const [spread, setSpread] = useState<string | null>(null);
  const done = spread === `${value.easing}|${value.easing_out}`;
  return (
    <>
      <Cards
        label="Movement"
        cols={PRESETS.length}
        options={PRESETS.map((p) => ({
          value: p.id,
          label: p.name,
          title: p.feel,
          art: <Curve easing={p.easing} picked={p.id === now} />,
        }))}
        value={now === "custom" ? null : now}
        onChange={(id) => onChange({ preset: id, ...presetPatch(id) })}
      />
      <Btn
        kind="soft"
        icon={done && <IconCheck size={16} stroke={2.2} />}
        onClick={() => {
          onApplyToAll();
          setSpread(`${value.easing}|${value.easing_out}`);
        }}
      >
        {done ? "Every move uses it now" : "Use it on every move in this video"}
      </Btn>
    </>
  );
}
