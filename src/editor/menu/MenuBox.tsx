import { useEffect, useLayoutEffect, useRef, useState, type KeyboardEvent } from "react";
import { AnimatePresence, motion } from "motion/react";
import { IconMessageCircle } from "@tabler/icons-react";
import { QUICK } from "../controls/springs";
import { MenuList } from "./MenuList";
import { placeBeside, placeBox } from "./place";
import { isRow, searchMenu, stepRow, type MenuItem, type MenuPoint, type MenuSpec } from "./types";

const win = () => ({ w: window.innerWidth, h: window.innerHeight });
const OPEN_SUB_MS = 60;
const SWAP_SUB_MS = 160;

export function MenuBox({ at, spec, close }: { at: MenuPoint; spec: MenuSpec; close: () => void }) {
  const box = useRef<HTMLDivElement>(null);
  const side = useRef<HTMLDivElement>(null);
  const field = useRef<HTMLInputElement>(null);
  const wait = useRef(0);
  const done = useRef(false);
  const [query, setQuery] = useState("");
  const [lit, setLit] = useState(-1);
  const [open, setOpen] = useState(-1);
  const [subLit, setSubLit] = useState(-1);
  const [pos, setPos] = useState({ left: at.x, top: at.y, origin: "0 0" });
  const [subPos, setSubPos] = useState({ left: 0, top: 0 });

  const words = query.trim();
  const found: MenuItem[] = words ? searchMenu(spec.items, words) : spec.items;
  const ask = spec.ask;
  const rows: MenuItem[] =
    words && ask
      ? [
          ...found,
          {
            label: `Ask for “${words}”`,
            icon: <IconMessageCircle size={17} stroke={1.7} />,
            run: () => ask(words),
          },
        ]
      : found;
  const openRow = rows[open];
  const sub = isRow(openRow) ? openRow.sub : undefined;

  useLayoutEffect(() => {
    const b = box.current!;
    setPos(placeBox(at, { w: b.offsetWidth, h: b.offsetHeight }, win()));
    field.current!.focus({ preventScroll: true });
  }, []); // eslint-disable-line react-hooks/exhaustive-deps
  useLayoutEffect(() => {
    const row = box.current!.querySelector<HTMLElement>(`[data-i="${open}"]`);
    const s = side.current;
    if (!row || !s) return;
    const left = pos.left + 4;
    const right = pos.left + box.current!.offsetWidth - 4;
    setSubPos(
      placeBeside(
        { left, right, top: pos.top + row.offsetTop - 6 },
        { w: s.offsetWidth, h: s.offsetHeight },
        win(),
      ),
    );
  }, [open, pos, query]);
  useEffect(() => () => clearTimeout(wait.current), []);

  const shut = () => {
    if (done.current) return;
    done.current = true;
    clearTimeout(wait.current);
    close();
  };
  const go = (row: MenuItem | undefined, k: number) => {
    if (done.current || !isRow(row) || row.off) return;
    if (row.sub) {
      setOpen(k);
      setLit(k);
      return;
    }
    shut();
    row.run?.();
  };
  const over = (k: number) => {
    setLit(k);
    clearTimeout(wait.current);
    const row = rows[k];
    const has = isRow(row) && !!row.sub;
    const ms = open >= 0 ? SWAP_SUB_MS : has ? OPEN_SUB_MS : 0;
    wait.current = window.setTimeout(() => {
      setOpen(has ? k : -1);
      setSubLit(-1);
    }, ms);
  };
  const leaveSub = () => {
    setOpen(-1);
    setSubLit(-1);
  };
  const enterSub = (k: number) => {
    setOpen(k);
    setSubLit(0);
  };
  const onKeyDown = (e: KeyboardEvent) => {
    e.stopPropagation();
    const inSub = !!sub && subLit >= 0;
    const row = rows[lit];
    const hasSub = isRow(row) && !!row.sub;
    if (e.key === "Escape" || e.key === "Tab") {
      if (inSub) leaveSub();
      else shut();
    } else if (e.key === "ArrowDown" || e.key === "ArrowUp") {
      const by = e.key === "ArrowDown" ? 1 : -1;
      if (inSub) setSubLit(stepRow(sub!, subLit, by));
      else {
        setOpen(-1);
        setLit(stepRow(rows, lit < 0 && by < 0 ? 0 : lit, by));
      }
    } else if (e.key === "ArrowRight" && !query && hasSub) enterSub(lit);
    else if (e.key === "ArrowLeft" && inSub) leaveSub();
    else if (e.key === "Enter") {
      if (inSub) go(sub![subLit], subLit);
      else if (hasSub) enterSub(lit);
      else go(rows[Math.max(0, lit)], Math.max(0, lit));
    } else return;
    e.preventDefault();
  };

  return (
    <>
      <motion.div
        ref={box}
        className="e-menu"
        role="menu"
        aria-label={spec.title}
        style={{ left: pos.left, top: pos.top, transformOrigin: pos.origin }}
        initial={{ opacity: 0, scale: 0.86, filter: "blur(6px)" }}
        animate={{ opacity: 1, scale: 1, filter: "blur(0px)" }}
        exit={{ opacity: 0, scale: 0.96, transition: { duration: 0.09 } }}
        transition={QUICK}
        onKeyDown={onKeyDown}
        onContextMenu={(e) => e.preventDefault()}
      >
        <input
          ref={field}
          className={spec.hint || query ? undefined : "still"}
          aria-label={spec.hint || "Find"}
          placeholder={spec.hint}
          value={query}
          autoComplete="off"
          spellCheck={false}
          onChange={(e) => {
            setQuery(e.target.value);
            leaveSub();
            setLit(e.target.value.trim() ? 0 : -1);
          }}
        />
        <MenuList
          rows={rows}
          lit={(k) => k === lit || k === open}
          onOver={over}
          onPick={(k) => go(rows[k], k)}
        />
      </motion.div>
      <AnimatePresence>
        {sub && (
          <motion.div
            key={open}
            ref={side}
            className={`e-menu sub${sub.some((s) => isRow(s) && s.picture) ? " pics" : ""}`}
            role="menu"
            style={subPos}
            initial={{ opacity: 0, x: -8, scale: 0.97 }}
            animate={{ opacity: 1, x: 0, scale: 1 }}
            exit={{ opacity: 0, transition: { duration: 0.07 } }}
            transition={QUICK}
            onPointerEnter={() => clearTimeout(wait.current)}
            onPointerLeave={() => setSubLit(-1)}
          >
            <MenuList
              rows={sub}
              lit={(k) => k === subLit}
              onOver={(k) => {
                clearTimeout(wait.current);
                setLit(open);
                setSubLit(k);
              }}
              onPick={(k) => go(sub[k], k)}
            />
          </motion.div>
        )}
      </AnimatePresence>
    </>
  );
}
