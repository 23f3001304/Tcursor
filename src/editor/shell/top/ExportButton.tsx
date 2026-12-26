import { useEffect, useRef, useState } from "react";
import { AnimatePresence, motion, useReducedMotion } from "motion/react";
import { IconAlertTriangle, IconCheck } from "@tabler/icons-react";
import { exportProject } from "../../../shared/ipc";
import { NONE, SOFT } from "../../controls/springs";
import type { useExportState } from "../../hooks/doc/useExportState";
import { readExportChoice, writeExportChoice } from "./exportChoice";
import { ExportDone, ExportFailed, ExportOptions, ExportRunning } from "./ExportSheet";

const POP = {
  initial: { opacity: 0, filter: "blur(6px)" },
  animate: { opacity: 1, filter: "blur(0px)" },
  exit: { opacity: 0, filter: "blur(6px)", transition: { duration: 0.08 } },
};

type Step = "idle" | "run" | "done" | "bad";

const Ring = ({ pct }: { pct: number }) => (
  <svg width="18" height="18" viewBox="0 0 18 18" aria-hidden>
    <circle cx="9" cy="9" r="7" />
    <motion.circle
      cx="9"
      cy="9"
      r="7"
      initial={false}
      animate={{ pathLength: pct / 100 }}
      transition={SOFT}
    />
  </svg>
);

export function ExportButton({
  folder,
  state,
}: {
  folder: string;
  state: ReturnType<typeof useExportState>;
}) {
  const still = useReducedMotion();
  const hold = useRef<HTMLDivElement>(null);
  const [open, setOpen] = useState(false);
  const [choice, setChoice] = useState(readExportChoice);
  const { exporting, pct, exportDone, exportError, exportPath } = state;
  const step: Step = exporting ? "run" : exportError ? "bad" : exportDone ? "done" : "idle";

  const reset = () => {
    state.setExportDone(false);
    state.setExportError(null);
    state.setExportPath("");
  };
  const close = () => {
    setOpen(false);
    if (step === "done" || step === "bad") reset();
  };
  const closeRef = useRef(close);
  closeRef.current = close;
  useEffect(() => {
    if (step === "done" || step === "bad") setOpen(true);
  }, [step]);
  useEffect(() => {
    if (!open) return;
    const outside = (e: PointerEvent) => {
      if (!hold.current?.contains(e.target as Node)) closeRef.current();
    };
    const key = (e: KeyboardEvent) => {
      if (e.key !== "Escape") return;
      e.stopImmediatePropagation();
      closeRef.current();
    };
    window.addEventListener("pointerdown", outside, true);
    window.addEventListener("keydown", key, true);
    return () => {
      window.removeEventListener("pointerdown", outside, true);
      window.removeEventListener("keydown", key, true);
    };
  }, [open]);

  const start = () => {
    writeExportChoice(choice);
    reset();
    state.startExport();
    setOpen(false);
    void exportProject(folder, choice).catch((e) => {
      state.setExporting(false);
      state.setExportError(String(e));
    });
  };
  const face = {
    idle: "Export",
    run: (
      <>
        <Ring pct={pct} />
        {pct}%
      </>
    ),
    done: (
      <>
        <IconCheck size={18} stroke={2.4} />
        Done
      </>
    ),
    bad: (
      <>
        <IconAlertTriangle size={17} />
        Stopped
      </>
    ),
  }[step];
  const id = open ? `sheet-${step}` : `face-${step}`;

  return (
    <div className="e-exhold" ref={hold}>
      <motion.div
        layout={!still}
        className={`e-exp ${open ? "open" : step}`}
        style={{ borderRadius: open ? 18 : 10 }}
        transition={still ? NONE : SOFT}
      >
        <AnimatePresence mode="popLayout" initial={false}>
          {open ? (
            <motion.div
              key={id}
              layout={still ? false : "position"}
              className="e-exp-sheet"
              role="dialog"
              aria-label="Export"
              onKeyDown={(e) => e.stopPropagation()}
              {...POP}
            >
              {step === "run" ? (
                <ExportRunning pct={pct} startedAt={state.exportStartedAt} onCancel={state.cancel} />
              ) : step === "bad" ? (
                <ExportFailed error={exportError ?? ""} onAgain={reset} />
              ) : step === "done" ? (
                <ExportDone path={exportPath} onAgain={reset} />
              ) : (
                <ExportOptions value={choice} onChange={setChoice} onStart={start} />
              )}
            </motion.div>
          ) : (
            <motion.button
              key={id}
              type="button"
              layout={still ? false : "position"}
              className="e-exp-face"
              aria-haspopup="dialog"
              onClick={() => setOpen(true)}
              {...POP}
            >
              {face}
            </motion.button>
          )}
        </AnimatePresence>
      </motion.div>
    </div>
  );
}
