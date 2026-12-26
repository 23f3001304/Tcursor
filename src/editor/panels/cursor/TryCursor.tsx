import { useRef, useState, type PointerEvent } from "react";
import { motion, useReducedMotion, useSpring } from "motion/react";
import type { ClickFxSettings, CursorSettings } from "../../../hud/settings/settings";
import { rgbCss } from "../../controls/Controls";
import { QUICK } from "../../controls/springs";
import { useGlyphFit } from "./useGlyphFit";
import { Arrow } from "./Arrow";
import { bounceOf } from "./cursorFeel";

const REST = { x: 0.42, y: 0.4 };
const GLYPH = 26;

export function TryCursor({
  cursor,
  clicks,
  sprite,
  wallpaper,
}: {
  cursor: CursorSettings;
  clicks: ClickFxSettings;
  sprite: string;
  wallpaper: string;
}) {
  const still = useReducedMotion();
  const box = useRef<HTMLDivElement>(null);
  const [ring, setRing] = useState(0);
  const loose = cursor.style === "enhanced" ? cursor.smoothness : 0;
  const spring = { stiffness: 120 + 1600 * (1 - loose) ** 2, damping: 26 };
  const x = useSpring(120, spring);
  const y = useSpring(44, spring);
  const px = GLYPH * (cursor.style === "enhanced" ? cursor.size : 1);
  const fit = useGlyphFit(cursor.style === "enhanced" ? sprite : "", px, px, px);
  const follow = (e: PointerEvent) => {
    const b = box.current!.getBoundingClientRect();
    const [nx, ny] = [e.clientX - b.left, e.clientY - b.top];
    if (still) {
      x.jump(nx);
      y.jump(ny);
    } else {
      x.set(nx);
      y.set(ny);
    }
  };
  const rest = () => {
    const b = box.current!.getBoundingClientRect();
    x.set(b.width * REST.x);
    y.set(b.height * REST.y);
  };
  const style = clicks.enabled ? clicks.style : "none";
  const bounce = cursor.style === "enhanced" ? bounceOf(cursor) : 0;
  return (
    <div
      ref={box}
      className="e-try"
      style={{ backgroundImage: wallpaper }}
      onPointerMove={follow}
      onPointerLeave={rest}
      onPointerDown={() => setRing((n) => n + 1)}
    >
      <motion.div style={{ x, y }}>
        {style !== "none" && ring > 0 && (
          <motion.i
            key={ring}
            className={`e-ring r-${style}`}
            style={{ color: rgbCss(clicks.color) }}
            initial={{ scale: 0.2, opacity: 0.4 + 0.6 * clicks.intensity }}
            animate={{ scale: 1.3, opacity: 0 }}
            transition={{ duration: 0.5, ease: "easeOut" }}
          />
        )}
        {cursor.style !== "hidden" && (
          <motion.div
            key={`b${ring}`}
            initial={{ scale: still || !ring ? 1 : 1 - 0.4 * bounce }}
            animate={{ scale: 1 }}
            transition={QUICK}
          >
            {sprite && cursor.style === "enhanced" ? (
              <span className="e-try-sprite" style={{ width: px, height: px }}>
                <img src={sprite} alt="" draggable={false} style={fit} />
              </span>
            ) : (
              <Arrow size={px} />
            )}
          </motion.div>
        )}
      </motion.div>
      <span>Try it here</span>
    </div>
  );
}
