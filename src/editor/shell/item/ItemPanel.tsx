import { useRef } from "react";
import { AnimatePresence, motion, useReducedMotion } from "motion/react";
import { IconX } from "@tabler/icons-react";
import { isMade } from "../../../shared/made/made";
import { Btn } from "../../controls/Controls";
import { SOFT } from "../../controls/springs";
import { EffectName } from "../../inspectors/made/fields/EffectName";
import { spanFor, type Picked } from "../../model/selected";
import { clock } from "../../util/clock";
import { Glyph } from "../glyphs/Glyph";
import { PagePane } from "../PagePane";
import type { ShellProps } from "../shellProps";
import { ItemPage } from "./ItemPage";
import { OnItem } from "./OnItem";

export function ItemPanel({ p, atOnce }: { p: ShellProps; atOnce: boolean }) {
  const still = useReducedMotion() || atOnce;
  const { picked, onItem, pick } = p.picks;
  const last = useRef<Picked | null>(null);
  if (onItem) last.current = picked;
  const own = last.current;
  const span = own?.hits.length === 1 ? spanFor(own.first) : null;
  const first = own?.hits.length === 1 ? own.first : null;
  const mine = first?.kind === "look" && isMade(first.look.look) ? first.look : null;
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
              title={
                mine ? (
                  <EffectName
                    name={own.label}
                    onName={(name) => p.applyOp({ op: "update_look", id: mine.id, made: { name } })}
                  />
                ) : (
                  own.label
                )
              }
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
              <OnItem p={p} picked={own} />
              <ItemPage p={p} picked={own} />
            </PagePane>
          </div>
        </motion.aside>
      )}
    </AnimatePresence>
  );
}
