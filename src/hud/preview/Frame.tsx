import { useState, type ReactNode } from "react";
import { AnimatePresence, motion } from "motion/react";
import { SOFT } from "../../editor/controls/springs";
import type { ModeAppearance } from "../settings/settings";
import type { ModeKey } from "../preferences/appearanceFields";
import { placed, sceneOf } from "./scene";
import "./preview.css";

const WIDE = 16 / 9;

export const BlankScreen = () => (
  <svg className="h-blank" viewBox="0 0 160 90" preserveAspectRatio="xMidYMid slice" aria-hidden>
    <rect className="bar" width="160" height="7" />
    <rect className="win" x="22" y="17" width="82" height="52" rx="3" />
    <rect className="top" x="22" y="17" width="82" height="8" rx="3" />
    <rect className="line" x="30" y="33" width="44" height="3" rx="1.5" />
    <rect className="line" x="30" y="40" width="62" height="3" rx="1.5" />
    <rect className="line" x="30" y="47" width="52" height="3" rx="1.5" />
    <rect className="win near" x="88" y="38" width="50" height="38" rx="3" />
    <rect className="top" x="88" y="38" width="50" height="8" rx="3" />
  </svg>
);

export function Frame({
  mode,
  ma,
  paper,
  picture,
  cam,
}: {
  mode: ModeKey;
  ma: ModeAppearance;
  paper: string;
  picture: string | null;
  cam: ReactNode;
}) {
  const [aspect, setAspect] = useState(WIDE);
  const scene = sceneOf(mode, ma, picture ? aspect : WIDE);
  const ring = ma.cam_ring;
  return (
    <div className="h-frame" style={paper ? { backgroundImage: `url("${paper}")` } : undefined}>
      {scene.screen && (
        <div className="h-screen" style={placed(scene.screen)}>
          {picture ? (
            <img
              src={picture}
              alt=""
              draggable={false}
              onLoad={(e) => setAspect(e.currentTarget.naturalWidth / e.currentTarget.naturalHeight || WIDE)}
            />
          ) : (
            <BlankScreen />
          )}
        </div>
      )}
      <AnimatePresence>
        {scene.cam && cam && (
          <motion.div
            key="cam"
            className="h-cam"
            style={{
              ...placed(scene.cam),
              ...(ring && {
                border: `${((ring.width * Math.min(scene.cam.w, scene.cam.h)) / 1080) * 100}cqh solid rgb(${ring.color.join(" ")})`,
              }),
            }}
            initial={{ opacity: 0, scale: 0.7 }}
            animate={{ opacity: 1, scale: 1 }}
            exit={{ opacity: 0, scale: 0.7, transition: { duration: 0.12 } }}
            transition={SOFT}
          >
            {cam}
          </motion.div>
        )}
      </AnimatePresence>
    </div>
  );
}
