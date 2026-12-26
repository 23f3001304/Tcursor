import { useCallback, useEffect, useRef, useState } from "react";
import { AnimatePresence, motion } from "motion/react";
import { SOFT } from "../../controls/springs";
import { truncateToastText } from "./toastText";

const SHORT_MS = 1600;
const READ_MS_PER_CHAR = 45;

export const toastMs = (text: string) => SHORT_MS + READ_MS_PER_CHAR * text.length;

export interface ToastMsg {
  id: number;
  text: string;
}

export function useUndoToast() {
  const [msg, setMsg] = useState<ToastMsg | null>(null);
  const idRef = useRef(0);
  const push = useCallback((text: string) => {
    idRef.current += 1;
    setMsg({ id: idRef.current, text: truncateToastText(text) });
  }, []);
  const onSwap = useCallback((kind: "undo" | "redo") => push(kind === "undo" ? "Undone" : "Redone"), [push]);
  const dismiss = useCallback(() => setMsg(null), []);
  return { msg, onSwap, push, dismiss };
}

export function Toast({ msg, onDone }: { msg: ToastMsg | null; onDone: () => void }) {
  useEffect(() => {
    if (!msg) return;
    const t = setTimeout(onDone, toastMs(msg.text));
    return () => clearTimeout(t);
  }, [msg, onDone]);

  return (
    <AnimatePresence mode="popLayout">
      {msg && (
        <motion.div
          key={msg.id}
          className="e-toast"
          role="status"
          initial={{ opacity: 0, y: -22, scale: 0.92 }}
          animate={{ opacity: 1, y: 0, scale: 1 }}
          exit={{ opacity: 0, y: -10, scale: 0.96, transition: { duration: 0.12 } }}
          transition={SOFT}
        >
          <span>{msg.text}</span>
        </motion.div>
      )}
    </AnimatePresence>
  );
}
