import { useRef } from "react";
import { AnimatePresence, motion, useReducedMotion } from "motion/react";
import { IconX } from "@tabler/icons-react";
import { Btn } from "../../controls/Controls";
import { SOFT } from "../../controls/springs";
import { spanFor, type Picked } from "../../model/selected";
import { clock } from "../../util/clock";
import { Glyph } from "../glyphs/Glyph";
import { PagePane } from "../PagePane";
import type { ShellProps } from "../shellProps";
import { ItemPage } from "./ItemPage";

export function ItemPanel({ p, atOnce }: { p: ShellProps; atOnce: boolean }) {
  const still = useReducedMotion() || atOnce;
  const { picked, onItem, pick } = p.picks;
  const last = useRef<Picked | null>(null);
  if (onItem) last.current = picked;
  const own = last.current;
  const span = own?.hits.length === 1 ? spanFor(own.first) : null;
  return (
    <AnimatePresence initial={false}>
      {onItem && own && (
        <motion.aside
          key="item"
          className="e-item"
          aria-label={`${own.label} settings`}
          initial={still ? false : { width: 0, opacity: 0 }}
          animate={{ width: "auto", opacity: 1 }}
          exit={{ width: 0, opacity: 0, transition: still ? { duration: 0 } : SOFT }}
          transition={SOFT}
        >
          <div className="e-item-in">
            <PagePane
              id={`${own.mark}-${own.hits.length > 1}`}
              title={own.label}
              icon={
                <span className={`e-tile lit t-${own.mark}`}>
                  <Glyph of={own.mark} size={17} />
                </span>
              }
              aside={
                <>
                  {span && (
                    <span className="e-page-time">
                      {clock(span[0], 0)} to {clock(span[1], 0)}
                    </span>
                  )}
                  <Btn
                    label={`Close ${own.label}`}
                    title="Done (Esc)"
                    icon={<IconX size={16} />}
                    onClick={() => pick([])}
                  />
                </>
              }
            >
              <ItemPage p={p} picked={own} />
            </PagePane>
          </div>
        </motion.aside>
      )}
    </AnimatePresence>
  );
}
