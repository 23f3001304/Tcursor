import { useEffect, useLayoutEffect, useRef, useState, type KeyboardEvent } from "react";
import { createPortal } from "react-dom";
import { motion } from "motion/react";
import { IconCheck } from "@tabler/icons-react";
import { pickerNextIndex } from "../../editor/controls/fields/Picker";
import {
  EDGE_MARGIN,
  placeStacked,
  portalHost,
  type Placement,
} from "../../editor/controls/surfaces/popoverPlace";
import { CARD } from "../window/hudSize";

export interface Choice {
  id: string;
  label: string;
}

const MAX_H = 220;
const CLEAR_OF_RECORD = CARD.pad + CARD.record - EDGE_MARGIN;

export function ChoiceMenu({
  anchor,
  label,
  options,
  value,
  onPick,
  onClose,
}: {
  anchor: HTMLElement;
  label: string;
  options: Choice[];
  value: string | null;
  onPick: (id: string) => void;
  onClose: () => void;
}) {
  const box = useRef<HTMLDivElement>(null);
  const [at, setAt] = useState<Placement | null>(null);
  const width = anchor.offsetWidth;

  useLayoutEffect(() => {
    const el = box.current!;
    const high = Math.min(MAX_H, el.scrollHeight);
    setAt(
      placeStacked(anchor.getBoundingClientRect(), width, high, innerWidth, innerHeight - CLEAR_OF_RECORD),
    );
    const items = el.querySelectorAll<HTMLElement>("button");
    (el.querySelector<HTMLElement>('[aria-selected="true"]') ?? items[0])?.focus({ preventScroll: true });
  }, [anchor, width]);

  useEffect(() => {
    const press = (e: PointerEvent) => {
      const to = e.target as Node;
      if (!box.current?.contains(to) && !anchor.contains(to)) onClose();
    };
    document.addEventListener("pointerdown", press);
    window.addEventListener("resize", onClose);
    return () => {
      document.removeEventListener("pointerdown", press);
      window.removeEventListener("resize", onClose);
    };
  }, [anchor, onClose]);

  const leave = () => {
    onClose();
    anchor.querySelector<HTMLElement>("button")?.focus();
  };
  const onKeyDown = (e: KeyboardEvent) => {
    if (e.key === "Escape" || e.key === "Tab") {
      e.preventDefault();
      return leave();
    }
    const items = [...box.current!.querySelectorAll<HTMLElement>("button")];
    const next = pickerNextIndex(e.key, items.indexOf(document.activeElement as HTMLElement), items.length);
    if (next === null) return;
    e.preventDefault();
    items[next].focus();
  };

  return createPortal(
    <motion.div
      ref={box}
      className="e-picker-menu h-menu"
      role="listbox"
      aria-label={label}
      style={{ left: at?.left, top: at?.top, width, maxHeight: MAX_H, visibility: at ? "visible" : "hidden" }}
      initial={{ opacity: 0, y: -4, scale: 0.98 }}
      animate={{ opacity: 1, y: 0, scale: 1 }}
      transition={{ duration: 0.12 }}
      onKeyDown={onKeyDown}
    >
      {options.map((o) => (
        <button
          key={o.id}
          type="button"
          role="option"
          className="e-picker-opt"
          aria-selected={o.id === value}
          onClick={() => {
            onPick(o.id);
            leave();
          }}
        >
          <span>{o.label}</span>
          {o.id === value && <IconCheck size={15} stroke={2.2} />}
        </button>
      ))}
    </motion.div>,
    portalHost(anchor),
  );
}
