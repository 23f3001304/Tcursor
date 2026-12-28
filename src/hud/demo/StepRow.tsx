import { useEffect, useRef } from "react";
import { IconArrowUp, IconX } from "@tabler/icons-react";
import { Btn, Picker, Slider } from "../../editor/controls/Controls";
import type { DemoStep } from "../../shared/ipc/demo";
import { as, KEYS, KINDS, kindOf, sideOf, SIDES } from "./steps";

const SMALL = { size: 16, stroke: 1.8 };

export function StepRow({
  step,
  nth,
  wrong,
  onChange,
  onUp,
  onRemove,
}: {
  step: DemoStep;
  nth: number;
  wrong: string | null;
  onChange: (s: DemoStep) => void;
  onUp?: () => void;
  onRemove: () => void;
}) {
  const row = useRef<HTMLLIElement>(null);
  useEffect(() => {
    if (wrong) row.current?.scrollIntoView?.({ block: "nearest", behavior: "smooth" });
  }, [wrong]);
  const kind = kindOf(step.do);
  const field = (key: "on" | "text", hint: string) => (
    <input
      className="e-input"
      value={step[key] ?? ""}
      placeholder={hint}
      aria-label={hint}
      spellCheck={false}
      onChange={(e) => onChange({ ...step, [key]: e.target.value })}
    />
  );
  return (
    <li ref={row} className={wrong ? "h-step wrong" : "h-step"} aria-label={`Step ${nth}`}>
      <div className="h-step-head">
        <Picker
          ariaLabel={`What step ${nth} does`}
          value={step.do}
          label={kind?.label ?? step.do}
          options={KINDS}
          onChange={(act) => onChange(as(act, step))}
        />
        <Btn label="Move up" icon={<IconArrowUp {...SMALL} />} disabled={!onUp} onClick={onUp} />
        <Btn label="Remove" icon={<IconX {...SMALL} />} onClick={onRemove} />
      </div>
      {step.do === "press" ? (
        <Picker
          ariaLabel="Key"
          value={step.text ?? "Enter"}
          options={KEYS}
          onChange={(text) => onChange({ ...step, text })}
        />
      ) : (
        <>
          {kind?.on && field("on", kind.on)}
          {kind?.text && field("text", kind.text)}
        </>
      )}
      {step.do === "drag" && (
        <Picker
          ariaLabel="Which way"
          value={sideOf(step.by ?? [1, 0])}
          options={SIDES}
          onChange={(v) => onChange({ ...step, by: SIDES.find((s) => s.value === v)!.by })}
        />
      )}
      {step.do === "wait" &&
        (step.on ? (
          field("on", "Until this is there")
        ) : (
          <Slider
            label="For"
            min={0.5}
            max={10}
            step={0.5}
            value={step.secs ?? 1}
            formatValue={(v) => `${v} s`}
            onChange={(secs) => onChange({ ...step, secs })}
          />
        ))}
      {wrong && <p role="alert">{wrong}</p>}
    </li>
  );
}
