import { motion } from "motion/react";
import { IconCheck, IconChevronRight } from "@tabler/icons-react";
import { QUICK } from "../controls/springs";
import type { MenuRow } from "./types";

const RISE = { off: { opacity: 0, y: 5 }, on: { opacity: 1, y: 0, transition: QUICK } };

export function MenuLine({
  row,
  index,
  lit,
  onOver,
  onPick,
}: {
  row: MenuRow;
  index: number;
  lit: boolean;
  onOver: () => void;
  onPick: () => void;
}) {
  const tick = row.on !== undefined;
  return (
    <motion.button
      type="button"
      role={tick ? "menuitemcheckbox" : "menuitem"}
      aria-checked={tick ? row.on : undefined}
      aria-haspopup={row.sub ? "menu" : undefined}
      aria-label={row.picture ? row.label : undefined}
      disabled={row.off}
      data-i={index}
      className={`e-menu-row${lit ? " lit" : ""}${row.bad ? " bad" : ""}${row.picture ? " pic" : ""}`}
      variants={RISE}
      onPointerEnter={onOver}
      onPointerMove={() => !lit && onOver()}
      onClick={onPick}
    >
      {row.picture ? (
        <>
          <i style={{ backgroundImage: row.picture }} />
          {row.on && <IconCheck size={16} stroke={2.6} />}
        </>
      ) : (
        <>
          {row.icon !== undefined && <span className="ic">{row.icon}</span>}
          <span className="name">{row.label}</span>
          {row.more && <small>{row.more}</small>}
          {row.keys && <kbd>{row.keys}</kbd>}
          {row.sub ? (
            <IconChevronRight className="end" size={15} />
          ) : (
            tick && <IconCheck className="end" size={16} stroke={2.4} style={{ opacity: row.on ? 1 : 0 }} />
          )}
        </>
      )}
    </motion.button>
  );
}
