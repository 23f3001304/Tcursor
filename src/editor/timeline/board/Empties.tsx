import { AnimatePresence, motion, useReducedMotion } from "motion/react";
import { Btn } from "../../controls/Controls";
import { NONE, SOFT } from "../../controls/springs";
import type { ShellProps } from "../../shell/shellProps";
import type { Look } from "../engine/state";
import type { Block, TrackId } from "../model/blocks";
import { openAddFrom } from "../bar/openAdd";

export function Empties({
  p,
  blocks,
  tracks,
  look,
}: {
  p: ShellProps;
  blocks: readonly Block[];
  tracks: readonly TrackId[];
  look: Look;
}) {
  const still = useReducedMotion();
  const quiet = !p.picks.picks.length && !look.carrying && !p.running;
  const free = (id: TrackId) =>
    quiet && tracks.includes(id) && ![...blocks, ...p.hints].some((b) => b.track === id);
  const rows: [TrackId, string, string, () => void][] = [
    ["zoom", "Click anywhere on this track to zoom in", "Zoom where I click", () => void p.auto.zoomClicks()],
    ["caption", "From what you say", "Write captions", p.writeCaptions],
    ["layout", "The camera sits in the corner", "Change layout", () => p.picks.openSection("layout")],
    ["effect", "Titles, blur, highlights", "Add an effect", () => openAddFrom(p.lineUi)],
  ];
  return (
    <AnimatePresence initial={false}>
      {rows.map(
        ([id, text, act, run]) =>
          free(id) && (
            <motion.div
              key={id}
              className="e-empty"
              data-track={id}
              initial={{ opacity: 0 }}
              animate={{ opacity: 1 }}
              exit={{ opacity: 0, transition: { duration: still ? 0 : 0.1 } }}
              transition={still ? NONE : SOFT}
            >
              <Btn onClick={run}>{act}</Btn>
              <span>{text}</span>
            </motion.div>
          ),
      )}
    </AnimatePresence>
  );
}
