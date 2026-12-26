import { motion, useReducedMotion } from "motion/react";
import { IconCopy, IconDots, IconMinus, IconPlus, IconRotateClockwise, IconTrash } from "@tabler/icons-react";
import { NONE, QUICK } from "../../controls/springs";
import { useMenu } from "../../menu/MenuHost";
import type { Picked } from "../../model/selected";
import type { ShellProps } from "../../shell/shellProps";
import { clipMenu } from "../menus/clipMenu";
import { oneOp } from "../model/blockOps";
import { NO_COPY } from "../model/blocks";
import { mainValue } from "./mainValue";

export function Quick({ p, picked }: { p: ShellProps; picked: Picked }) {
  const still = useReducedMotion();
  const menu = useMenu();
  const { edits, doc } = p;
  const { first, hits } = picked;
  const main = picked.same ? mainValue(hits, doc.settings.clickfx.spotlight_dim) : null;
  const onlyClip = first.kind === "clip" && doc.clips.length < 2;
  return (
    <motion.div
      className="e-quick"
      role="toolbar"
      aria-label={picked.label}
      initial={still ? false : { opacity: 0, y: 10, scale: 0.86 }}
      animate={{ opacity: 1, y: 0, scale: 1 }}
      transition={still ? NONE : QUICK}
      onContextMenu={(e) => e.preventDefault()}
    >
      {main && (
        <>
          <button
            type="button"
            aria-label={`Less: ${main.name}`}
            title={`${main.name}: less`}
            onClick={() => void edits.run(oneOp(main.less))}
          >
            <IconMinus size={15} />
          </button>
          <output aria-label={main.name}>{main.text}</output>
          <button
            type="button"
            aria-label={`More: ${main.name}`}
            title={`${main.name}: more`}
            onClick={() => void edits.run(oneOp(main.more))}
          >
            <IconPlus size={15} />
          </button>
          <hr />
        </>
      )}
      {picked.same && first.kind === "cut" ? (
        <button type="button" className="words" onClick={() => void edits.remove()}>
          <IconRotateClockwise size={15} />
          Bring back
        </button>
      ) : (
        <>
          {!hits.every((h) => NO_COPY.has(h.kind)) && (
            <button
              type="button"
              aria-label="Duplicate"
              title="Duplicate (Ctrl D)"
              onClick={() => void edits.duplicate()}
            >
              <IconCopy size={16} stroke={1.8} />
            </button>
          )}
          {!onlyClip && (
            <button
              type="button"
              aria-label="Delete"
              title="Delete (Del)"
              onClick={() => void edits.remove()}
            >
              <IconTrash size={16} stroke={1.8} />
            </button>
          )}
        </>
      )}
      <button
        type="button"
        className="all"
        aria-label="All options"
        title="All options (right-click)"
        onClick={(e) => {
          const b = e.currentTarget.getBoundingClientRect();
          menu.open({ x: b.left, y: b.bottom + 8 }, clipMenu(p, p.timeMsRef.current));
        }}
      >
        <IconDots size={17} />
      </button>
    </motion.div>
  );
}
