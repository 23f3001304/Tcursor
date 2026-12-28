import type { ReactNode } from "react";
import { AnimatePresence, motion } from "motion/react";
import { SOFT } from "../../editor/controls/springs";
import { CardHead } from "./CardHead";
import { Note, type Said } from "./Note";
import type { Page } from "./useViews";

const TITLES: Record<Page, string> = {
  home: "TCursor",
  screens: "What to record",
  recordings: "Recordings",
  settings: "Settings",
  demo: "Let TCursor record a demo",
};

const AWAY = 28;

export function IdleCard({
  page,
  onPage,
  note,
  onDismiss,
  onMinimize,
  onClose,
  children,
}: {
  page: Page;
  onPage: (page: Page) => void;
  note: Said | null;
  onDismiss: () => void;
  onMinimize: () => void;
  onClose: () => void;
  children: ReactNode;
}) {
  const from = page === "home" ? -AWAY : AWAY;
  return (
    <div className={page === "home" ? "h-card" : "h-card deep"}>
      <CardHead
        title={TITLES[page]}
        onBack={page === "home" ? undefined : () => onPage("home")}
        onDemo={() => onPage("demo")}
        onRecordings={() => onPage("recordings")}
        onSettings={() => onPage("settings")}
        onMinimize={onMinimize}
        onClose={onClose}
      />
      <AnimatePresence mode="popLayout" initial={false} custom={from}>
        <motion.main
          key={page}
          className="h-page"
          custom={from}
          variants={{
            off: (x: number) => ({ opacity: 0, x }),
            on: { opacity: 1, x: 0 },
            gone: (x: number) => ({ opacity: 0, x: -x, transition: { duration: 0.12 } }),
          }}
          initial="off"
          animate="on"
          exit="gone"
          transition={SOFT}
        >
          {children}
        </motion.main>
      </AnimatePresence>
      <Note said={note} onClose={onDismiss} />
    </div>
  );
}
