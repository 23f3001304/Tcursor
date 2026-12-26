import { motion } from "motion/react";
import { MenuLine } from "./MenuLine";
import { isRow, type MenuItem } from "./types";

const LIST = { off: {}, on: { transition: { staggerChildren: 0.016 } } };

export function MenuList({
  rows,
  lit,
  onOver,
  onPick,
}: {
  rows: readonly MenuItem[];
  lit: (k: number) => boolean;
  onOver: (k: number) => void;
  onPick: (k: number) => void;
}) {
  return (
    <motion.div className="e-menu-list e-scroll" variants={LIST} initial="off" animate="on">
      {rows.map((r, k) =>
        isRow(r) ? (
          <MenuLine
            key={r.label}
            row={r}
            index={k}
            lit={lit(k)}
            onOver={() => onOver(k)}
            onPick={() => onPick(k)}
          />
        ) : (
          <hr key={`line-${k}`} />
        ),
      )}
      {!rows.length && <p>Nothing by that name</p>}
    </motion.div>
  );
}
