import { useEffect, useId, useRef, useState, type ReactNode } from "react";
import { AnimatePresence, motion, useReducedMotion } from "motion/react";
import { IconChevronDown } from "@tabler/icons-react";
import { NONE, QUICK, SOFT } from "../springs";

const key = (id: string) => `tcursor.panel.more.${id}`;

const OPEN_EVENT = "tcursor:open-disclosure";
const REVEAL_MS = 140;

export function readDisclosure(id: string, start = false): boolean {
  try {
    const kept = localStorage.getItem(key(id));
    return kept === null ? start : kept === "1";
  } catch {
    return start;
  }
}

export function writeDisclosure(id: string, open: boolean): void {
  try {
    localStorage.setItem(key(id), open ? "1" : "0");
  } catch {}
}

export function openDisclosure(id: string): void {
  writeDisclosure(id, true);
  window.dispatchEvent(new CustomEvent(OPEN_EVENT, { detail: id }));
}

export function Disclosure({
  id,
  label = "Fine-tune",
  note,
  start = false,
  children,
}: {
  id: string;
  label?: string;
  note?: string;
  start?: boolean;
  children: ReactNode;
}) {
  const bodyId = useId();
  const still = useReducedMotion();
  const [open, setOpen] = useState(() => readDisclosure(id, start));
  const head = useRef<HTMLButtonElement>(null);
  useEffect(() => {
    const onOpen = (e: Event) => {
      if ((e as CustomEvent<string>).detail === id) setOpen(true);
    };
    window.addEventListener(OPEN_EVENT, onOpen);
    return () => window.removeEventListener(OPEN_EVENT, onOpen);
  }, [id]);
  const toggle = () => {
    const next = !open;
    setOpen(next);
    writeDisclosure(id, next);
    if (next)
      setTimeout(
        () => head.current?.scrollIntoView?.({ block: "start", behavior: still ? "auto" : "smooth" }),
        REVEAL_MS,
      );
  };

  return (
    <div className="e-more">
      <button
        ref={head}
        type="button"
        className="e-more-btn"
        aria-expanded={open}
        aria-controls={bodyId}
        onClick={toggle}
      >
        {label}
        {note && <span className="e-more-note">{note}</span>}
        <motion.span
          className="e-more-chev"
          initial={false}
          animate={{ rotate: open ? 180 : 0 }}
          transition={still ? NONE : QUICK}
        >
          <IconChevronDown size={14} stroke={2.4} />
        </motion.span>
      </button>
      <AnimatePresence initial={false}>
        {open && (
          <motion.div
            id={bodyId}
            className="e-more-body"
            key="body"
            initial={{ height: 0, opacity: 0 }}
            animate={{ height: "auto", opacity: 1 }}
            exit={{ height: 0, opacity: 0 }}
            transition={still ? NONE : SOFT}
          >
            <div className="e-more-inner">{children}</div>
          </motion.div>
        )}
      </AnimatePresence>
    </div>
  );
}
