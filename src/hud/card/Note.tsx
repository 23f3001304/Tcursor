import { AnimatePresence, motion } from "motion/react";
import { IconAlertTriangle, IconMovie, IconX } from "@tabler/icons-react";
import { Btn } from "../../editor/controls/Controls";
import { SOFT } from "../../editor/controls/springs";

export interface Said {
  text: string;
  onOpen?: () => void;
}

export function Note({ said, onClose }: { said: Said | null; onClose: () => void }) {
  return (
    <AnimatePresence>
      {said && (
        <motion.div
          key={said.text}
          className={said.onOpen ? "h-note good" : "h-note"}
          role="alert"
          initial={{ opacity: 0, y: -12 }}
          animate={{ opacity: 1, y: 0 }}
          exit={{ opacity: 0, y: -8, transition: { duration: 0.12 } }}
          transition={SOFT}
        >
          {said.onOpen ? (
            <IconMovie size={18} stroke={1.8} aria-hidden />
          ) : (
            <IconAlertTriangle size={18} stroke={1.8} aria-hidden />
          )}
          <p>{said.text}</p>
          {said.onOpen && (
            <Btn kind="soft" onClick={said.onOpen}>
              Open
            </Btn>
          )}
          <Btn label="Dismiss" icon={<IconX size={16} stroke={1.8} />} onClick={onClose} />
        </motion.div>
      )}
    </AnimatePresence>
  );
}
