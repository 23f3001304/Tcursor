import { useMemo, useState } from "react";
import { motion, useReducedMotion } from "motion/react";
import { IconAdjustmentsHorizontal } from "@tabler/icons-react";
import type { BackgroundSettings } from "../../../hud/settings/settings";
import type { BackgroundThumb } from "../../../shared/ipc";
import { ColorInput, Shelf, Slider, type Rgb } from "../../controls/Controls";
import { QUICK } from "../../controls/springs";
import { gradientCss, isPreset } from "./backgroundPresets";
import { PAPERS_SHOWN, Pic, spreadFirst } from "./Papers";

const between = (a: Rgb, b: Rgb): Rgb => [0, 1, 2].map((i) => Math.round((a[i] + b[i]) / 2)) as Rgb;

export function GradientPapers({
  bg,
  thumbs,
  setBg,
}: {
  bg: BackgroundSettings;
  thumbs: BackgroundThumb[];
  setBg: (patch: Partial<BackgroundSettings>) => void;
}) {
  const still = useReducedMotion();
  const presets = useMemo(() => thumbs.filter((t) => t.kind === "gradient"), [thumbs]);
  const on = bg.kind === "gradient";
  const picked = on ? (presets.find((t) => isPreset(t, bg))?.id ?? null) : null;
  const [asked, setAsked] = useState(false);
  const own = on && (asked || (picked === null && presets.length > 0));
  const mid = bg.gradient_mid ?? null;
  const edit = (patch: Partial<BackgroundSettings>) => setBg({ kind: "gradient", ...patch });
  const pick = (id: string) => {
    const g = presets.find((t) => t.id === id)?.gradient;
    if (!g) return;
    setAsked(false);
    edit({
      gradient_from: g.from,
      gradient_mid: g.mid ?? null,
      gradient_to: g.to,
      gradient_angle_deg: g.angle_deg,
    });
  };
  const mine = gradientCss(bg.gradient_from, mid, bg.gradient_to, bg.gradient_angle_deg);
  const options = useMemo(
    () =>
      spreadFirst(
        presets.map((t) => ({ value: t.id, label: t.name, group: t.group, art: <Pic t={t} /> })),
        PAPERS_SHOWN,
      ),
    [presets],
  );
  return (
    <>
      <Shelf
        label="Gradient"
        many="gradients"
        bare
        count={PAPERS_SHOWN}
        options={options}
        value={own ? null : picked}
        onChange={pick}
        tail={
          <motion.button
            type="button"
            aria-label="Your own gradient"
            aria-pressed={own}
            whileTap={still ? undefined : { scale: 0.95 }}
            transition={QUICK}
            onClick={() => {
              setAsked(true);
              edit({});
            }}
          >
            <span className="e-card-art">
              {own ? (
                <span className="e-card-pic" style={{ background: mine }} />
              ) : (
                <span className="e-card-own">
                  <IconAdjustmentsHorizontal size={18} stroke={1.7} />
                  Your own
                </span>
              )}
              {own && <b />}
            </span>
          </motion.button>
        }
      />
      {own && (
        <>
          <div className="e-stops">
            <ColorInput
              value={bg.gradient_from}
              label="From"
              ariaLabel="First colour"
              onChange={(c) => edit({ gradient_from: c })}
            />
            <ColorInput
              value={mid ?? between(bg.gradient_from, bg.gradient_to)}
              label="Middle"
              ariaLabel="Middle colour"
              onChange={(c) => edit({ gradient_mid: c })}
            />
            <ColorInput
              value={bg.gradient_to}
              label="To"
              ariaLabel="Last colour"
              onChange={(c) => edit({ gradient_to: c })}
            />
          </div>
          <Slider
            min={0}
            max={360}
            step={5}
            value={Math.round(bg.gradient_angle_deg)}
            onChange={(v) => edit({ gradient_angle_deg: v })}
            label="Direction"
            formatValue={(v) => `${Math.round(v)}°`}
          />
        </>
      )}
    </>
  );
}
