import { useState } from "react";
import { IconX } from "@tabler/icons-react";
import type { Pose } from "../../../../../shared/words/types";
import { REST } from "../../../../../shared/words/words";
import { Btn, Picker, Slider, SwitchRow } from "../../../../controls/Controls";
import { OneTone } from "../../look/Tones";
import { isAt, POSE_FIELDS, sayUnit, STEP_OF, type PoseField, type PoseKey } from "../../model/motion/pose";

const EXTRA: readonly { value: PoseKey; label: string }[] = [
  { value: "tone", label: "Colour" },
  { value: "slot", label: "Cut off at its line" },
];
const FIRST_TONE = "#ff5b3d";

const firstOf = (key: PoseKey): Partial<Pose> => {
  if (key === "tone") return { tone: FIRST_TONE };
  if (key === "slot") return { slot: true };
  return { [key]: POSE_FIELDS.find((f) => f.key === key)!.first };
};

// A row stays while the card is open, also when it is dragged through the value of rest.
export function PoseFields({
  pose,
  onChange,
  onDrop,
}: {
  pose: Partial<Pose>;
  onChange: (change: Partial<Pose>) => unknown;
  onDrop: (key: PoseKey) => unknown;
}) {
  const [held, setHeld] = useState<ReadonlySet<PoseKey>>(new Set());
  const shown = (key: PoseKey) => held.has(key) || isAt(pose, key);
  const hold = (key: PoseKey, on: boolean) =>
    setHeld((was) => new Set(on ? [...was, key] : [...was].filter((k) => k !== key)));
  const drop = (key: PoseKey) => {
    hold(key, false);
    void onDrop(key);
  };
  const off = (key: PoseKey, label: string) => (
    <Btn label={`Without: ${label}`} icon={<IconX size={14} stroke={2} />} onClick={() => drop(key)} />
  );
  const row = (f: PoseField) => {
    const value = pose[f.key] ?? REST[f.key];
    return (
      <div className="e-prop" key={f.key}>
        <Slider
          min={Math.min(f.min, value)}
          max={Math.max(f.max, value)}
          step={STEP_OF[f.unit]}
          value={value}
          onChange={(v) => {
            hold(f.key, true);
            void onChange({ [f.key]: v });
          }}
          label={f.label}
          formatValue={(v) => sayUnit(f.unit, v)}
        />
        {off(f.key, f.label)}
      </div>
    );
  };
  const left = [...POSE_FIELDS.map((f) => ({ value: f.key as PoseKey, label: f.label })), ...EXTRA].filter(
    (o) => !shown(o.value),
  );
  return (
    <>
      {POSE_FIELDS.filter((f) => shown(f.key)).map(row)}
      {shown("tone") && (
        <OneTone
          label="Colour"
          tone={pose.tone ?? null}
          first={FIRST_TONE}
          onChange={(tone) => (tone ? onChange({ tone }) : drop("tone"))}
        />
      )}
      {shown("slot") && (
        <SwitchRow
          label="Cut off at its line"
          hint="As if it came out of a slot"
          on={pose.slot ?? false}
          onChange={(slot) => (slot ? void onChange({ slot }) : drop("slot"))}
        />
      )}
      {left.length > 0 && (
        <Picker<string>
          value=""
          options={left}
          ariaLabel="Add a change"
          label="Add a change"
          onChange={(key) => {
            hold(key as PoseKey, true);
            void onChange(firstOf(key as PoseKey));
          }}
        />
      )}
    </>
  );
}
