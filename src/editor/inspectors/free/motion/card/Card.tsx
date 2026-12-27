import type { ReactNode } from "react";
import { AnimatePresence, motion, useReducedMotion } from "motion/react";
import { IconChevronDown, IconTrash } from "@tabler/icons-react";
import { Btn } from "../../../../controls/Controls";
import { NONE, QUICK, SOFT } from "../../../../controls/springs";

// `span` is where on the length of the block it happens, from 0 to 1.
export function Card({
  name,
  says,
  span,
  open,
  onOpen,
  onDrop,
  children,
}: {
  name: string;
  says: string;
  span?: readonly [from: number, to: number];
  open: boolean;
  onOpen: () => void;
  onDrop?: () => void;
  children: ReactNode;
}) {
  const still = useReducedMotion();
  const share = (v: number) => `${Math.max(0, Math.min(1, v)) * 100}%`;
  return (
    <div className={open ? "e-act on" : "e-act"}>
      <button
        type="button"
        className={span ? "e-act-head" : "e-act-head plain"}
        aria-expanded={open}
        onClick={onOpen}
      >
        <span>
          <strong>{name}</strong>
          <small>{says}</small>
        </span>
        <motion.span
          className="e-more-chev"
          initial={false}
          animate={{ rotate: open ? 180 : 0 }}
          transition={still ? NONE : QUICK}
        >
          <IconChevronDown size={14} stroke={2.4} />
        </motion.span>
        {span && (
          <span className="e-act-when" aria-hidden>
            <i style={{ left: share(span[0]), right: share(1 - span[1]) }} />
          </span>
        )}
      </button>
      <AnimatePresence initial={false}>
        {open && (
          <motion.div
            className="e-act-body"
            initial={{ height: 0, opacity: 0 }}
            animate={{ height: "auto", opacity: 1 }}
            exit={{ height: 0, opacity: 0 }}
            transition={still ? NONE : SOFT}
          >
            <div>
              {children}
              {onDrop && (
                <Btn kind="soft" icon={<IconTrash size={15} stroke={1.8} />} onClick={onDrop}>
                  Remove this
                </Btn>
              )}
            </div>
          </motion.div>
        )}
      </AnimatePresence>
    </div>
  );
}
