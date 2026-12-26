import type { CSSProperties } from "react";
import { motion, useReducedMotion } from "motion/react";
import { QUICK } from "../../controls/springs";
import { Glyph } from "../glyphs/Glyph";
import { sectionsFor, type Section } from "./sections";

export function Rail({
  section,
  hasWebcam,
  wallpaper,
  openSection,
}: {
  section: Section;
  hasWebcam: boolean;
  wallpaper: string;
  openSection: (id: Section) => void;
}) {
  const still = useReducedMotion();
  const all = sectionsFor(hasWebcam);
  return (
    <nav className="e-rail" aria-label="Sections" style={{ "--n": all.length } as CSSProperties}>
      {all.map((s) => (
        <motion.button
          key={s.id}
          type="button"
          aria-label={s.label}
          title={s.label}
          aria-current={section === s.id}
          whileTap={still ? undefined : { scale: 0.94 }}
          transition={QUICK}
          onClick={() => openSection(s.id)}
        >
          <span
            className={`e-tile t-${s.mark}`}
            style={s.id === "background" && wallpaper ? { backgroundImage: wallpaper } : undefined}
          >
            <Glyph of={s.mark} size={27} />
          </span>
          <span className="e-rail-name">{s.label}</span>
        </motion.button>
      ))}
    </nav>
  );
}
