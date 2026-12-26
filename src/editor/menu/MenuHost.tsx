import { createContext, useCallback, useContext, useMemo, useRef, useState, type ReactNode } from "react";
import { AnimatePresence } from "motion/react";
import { MenuBox } from "./MenuBox";
import type { MenuPoint, MenuSpec } from "./types";
import "./menu.css";

interface MenuApi {
  open: (at: MenuPoint, spec: MenuSpec) => void;
  close: () => void;
}

const Menus = createContext<MenuApi>({ open: () => {}, close: () => {} });

export const useMenu = () => useContext(Menus);

export const below = (el: Element): MenuPoint => {
  const b = el.getBoundingClientRect();
  return { x: b.left, y: b.bottom + 6 };
};

export function MenuHost({ children }: { children: ReactNode }) {
  const [menu, setMenu] = useState<{ id: number; at: MenuPoint; spec: MenuSpec } | null>(null);
  const count = useRef(0);
  const back = useRef<HTMLElement | null>(null);
  const close = useCallback(() => {
    setMenu(null);
    back.current?.focus?.({ preventScroll: true });
    back.current = null;
  }, []);
  const open = useCallback((at: MenuPoint, spec: MenuSpec) => {
    if (!spec.items.length) return;
    const was = document.activeElement;
    if (was instanceof HTMLElement && !was.closest(".e-menu") && was !== document.body) back.current = was;
    setMenu({ id: ++count.current, at, spec });
  }, []);
  const api = useMemo(() => ({ open, close }), [open, close]);
  return (
    <Menus.Provider value={api}>
      {children}
      {menu && <div className="e-veil" onPointerDown={close} onContextMenu={(e) => e.preventDefault()} />}
      <AnimatePresence>
        {menu && <MenuBox key={menu.id} at={menu.at} spec={menu.spec} close={close} />}
      </AnimatePresence>
    </Menus.Provider>
  );
}
