import { useId, useLayoutEffect, useRef, useState, type ReactNode } from "react";
import { createPortal } from "react-dom";
import { AnimatePresence, motion, useIsPresent } from "motion/react";
import { IconX } from "@tabler/icons-react";
import { Btn } from "../../controls/Controls";
import { SOFT } from "../../controls/springs";
import { useSheetKeys } from "./useSheetKeys";
import "./dialogs.css";

export interface SheetProps {
  open: boolean;
  title: string;
  size: "ask" | "form" | "wide" | "pages";
  onClose: () => void;
  onEnter?: () => void;
  closeKey?: string;
  children: ReactNode;
}

function SheetBox({ title, size, onClose, onEnter, closeKey, children }: SheetProps) {
  const here = useIsPresent();
  const id = useId();
  const box = useRef<HTMLDivElement>(null);
  const onKeyDown = useSheetKeys(box, { here, onClose, onEnter, closeKey });
  const asks = size === "ask";
  return (
    <div className="e-dlg" style={here ? undefined : { pointerEvents: "none" }} onKeyDown={onKeyDown}>
      <motion.div
        className="e-dlg-veil"
        initial={{ opacity: 0 }}
        animate={{ opacity: 1 }}
        exit={{ opacity: 0 }}
        transition={{ duration: 0.16 }}
        onMouseDown={(e) => e.preventDefault()}
        onClick={onClose}
      />
      <motion.div
        ref={box}
        className={`e-dlg-box ${size}`}
        role={asks ? "alertdialog" : "dialog"}
        aria-modal
        aria-labelledby={id}
        tabIndex={-1}
        initial={{ opacity: 0, scale: 0.94, y: 14 }}
        animate={{ opacity: 1, scale: 1, y: 0 }}
        exit={{ opacity: 0, scale: 0.97, y: 6, transition: { duration: 0.11 } }}
        transition={SOFT}
      >
        <header className="e-dlg-head">
          <h2 id={id}>{title}</h2>
          {!asks && <Btn label="Close" title="Close (Esc)" icon={<IconX size={16} />} onClick={onClose} />}
        </header>
        {children}
      </motion.div>
    </div>
  );
}

export function Sheet(p: SheetProps) {
  const [host, setHost] = useState<Element | null>(null);
  useLayoutEffect(() => {
    if (p.open) setHost(document.querySelector(".editor, .hud") ?? document.body);
  }, [p.open]);
  if (!host) return null;
  return createPortal(<AnimatePresence>{p.open && <SheetBox key="sheet" {...p} />}</AnimatePresence>, host);
}
