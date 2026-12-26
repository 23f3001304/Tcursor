import { memo } from "react";
import { AnimatePresence, motion } from "motion/react";

export const Backdrop = memo(function Backdrop({ url }: { url: string }) {
  return (
    <div className="e-light" aria-hidden>
      <AnimatePresence initial={false}>
        {url && (
          <motion.i
            key={url}
            style={{ backgroundImage: `url("${url}")` }}
            initial={{ opacity: 0 }}
            animate={{ opacity: 1 }}
            exit={{ opacity: 0 }}
            transition={{ duration: 0.7 }}
          />
        )}
      </AnimatePresence>
    </div>
  );
});
