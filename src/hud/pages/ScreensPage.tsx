import { useEffect } from "react";
import { motion } from "motion/react";
import { QUICK } from "../../editor/controls/springs";
import { parseTarget, type DisplayInfo } from "../devices/selectDevices";
import { BlankScreen } from "../preview/Frame";
import { usePicture } from "../preview/pictures/usePicture";
import "./pages.css";

const PICTURE_W = 340;
const SCREEN_EVERY_MS = 1000;

interface Entry {
  id: string;
  name: string;
  size: string | null;
  window: boolean;
}

function Target({ t, on, onPick }: { t: Entry; on: boolean; onPick: () => void }) {
  const picture = usePicture(t.id, PICTURE_W, t.window ? null : SCREEN_EVERY_MS);
  return (
    <motion.button
      type="button"
      className="h-target"
      aria-pressed={on}
      title={t.name}
      whileTap={{ scale: 0.97 }}
      transition={QUICK}
      onClick={onPick}
    >
      <span className="h-shot">
        {picture ? <img src={picture} alt="" draggable={false} /> : <BlankScreen />}
        {on && <b />}
      </span>
      <span className="h-name">{t.name}</span>
      {t.size && <small>{t.size}</small>}
    </motion.button>
  );
}

export function ScreensPage({
  targets,
  value,
  onRefresh,
  onPick,
}: {
  targets: DisplayInfo[];
  value: string | null;
  onRefresh: () => void;
  onPick: (id: string) => void;
}) {
  useEffect(onRefresh, [onRefresh]);
  const all: Entry[] = targets.map((t, i) => ({ id: t.id, ...parseTarget(t, i) }));
  const groups = [
    { name: "Screens", list: all.filter((t) => !t.window) },
    { name: "Windows", list: all.filter((t) => t.window) },
  ];
  return (
    <div className="e-roll">
      <div>
        {groups.map(
          (g) =>
            g.list.length > 0 && (
              <section className="e-group" key={g.name}>
                <h3>{g.name}</h3>
                <div className="h-grid">
                  {g.list.map((t) => (
                    <Target key={t.id} t={t} on={t.id === value} onPick={() => onPick(t.id)} />
                  ))}
                </div>
              </section>
            ),
        )}
        {!all.length && <p>No screen was found. Plug one in, or restart TCursor.</p>}
      </div>
    </div>
  );
}
