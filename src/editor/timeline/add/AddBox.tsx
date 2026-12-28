import { useLayoutEffect, useMemo, useRef, useState, type KeyboardEvent } from "react";
import { AnimatePresence, motion, useReducedMotion } from "motion/react";
import { IconChevronRight } from "@tabler/icons-react";
import { NONE, QUICK, SOFT } from "../../controls/springs";
import { placeBox } from "../../menu/place";
import type { ShellProps } from "../../shell/shellProps";
import { clock } from "../../util/clock";
import { ThingArt, useStills } from "../../panels/effects/gallery/ThingArt";
import { useAssets } from "../../hooks/assets/assets";
import { assetThing, GRAPHIC_THINGS } from "../model/graphicThings";
import { EVERY_LOOK, wantsWords } from "../model/lookThings";
import { MUSIC_THINGS, SOUND_THINGS } from "../model/soundThings";
import { keyOf, thingsFor, type Thing } from "../model/things";
import type { AddAt } from "../useLineUi";
import { findThings } from "./findThings";
import { Pulled } from "./Pulled";
import { useCarry } from "./useCarry";
import "./add.css";

const COLS = 3;
const STEP: Record<string, number> = { ArrowRight: 1, ArrowLeft: -1, ArrowDown: COLS, ArrowUp: -COLS };
const LIST = { off: {}, on: { transition: { staggerChildren: 0.02 } } };
const TILE = {
  off: { opacity: 0, y: 10, scale: 0.94 },
  on: { opacity: 1, y: 0, scale: 1, transition: SOFT },
};

function Box({ p, at }: { p: ShellProps; at: AddAt }) {
  const still = useReducedMotion();
  const box = useRef<HTMLDivElement>(null);
  const field = useRef<HTMLInputElement>(null);
  const done = useRef(false);
  const [query, setQuery] = useState("");
  const [lit, setLit] = useState(-1);
  const [pos, setPos] = useState({ left: at.x, top: at.y, origin: "0 100%" });
  const [tall, setTall] = useState<number>();
  const pics = useStills(p);
  const assets = useAssets();
  const all = useMemo(() => {
    const more = query.trim()
      ? [...assets.map(assetThing), ...EVERY_LOOK, ...GRAPHIC_THINGS, ...MUSIC_THINGS, ...SOUND_THINGS]
      : [];
    return findThings([...thingsFor(p.hasWebcam), ...more], query);
  }, [p.hasWebcam, query, assets]);

  useLayoutEffect(() => {
    const b = box.current!;
    setPos(placeBox(at, { w: b.offsetWidth, h: b.offsetHeight }, { w: innerWidth, h: innerHeight }));
    setTall(b.offsetHeight);
    field.current!.focus({ preventScroll: true });
  }, []); // eslint-disable-line react-hooks/exhaustive-deps

  const shut = () => {
    done.current = true;
    (document.activeElement as HTMLElement | null)?.blur();
    p.lineUi.closeAdd();
  };
  const made = (thing: Thing, ids: readonly string[]) => {
    if (ids.length && wantsWords(thing)) p.focusWords();
  };
  const add = async (thing: Thing) => {
    if (done.current) return;
    shut();
    made(thing, await p.edits.add(thing, at.t));
  };
  const carry = useCarry(
    p.line.current,
    (thing, spot) => void p.edits.place(thing, spot).then((ids) => made(thing, ids)),
    shut,
  );

  const keys = (e: KeyboardEvent) => {
    e.stopPropagation();
    const by = STEP[e.key];
    if (by) setLit((k) => Math.max(0, Math.min(all.length - 1, k < 0 ? 0 : k + by)));
    else if (e.key === "Enter" && all.length) void add(all[Math.max(0, lit)]);
    else if (e.key === "Escape") {
      carry.drop();
      shut();
    } else return;
    e.preventDefault();
  };

  return (
    <>
      <motion.div
        ref={box}
        className={`e-menu e-add${carry.pulled ? " gone" : ""}`}
        role="dialog"
        aria-label="Add"
        style={{ left: pos.left, top: pos.top, maxHeight: tall, transformOrigin: pos.origin }}
        initial={still ? false : { opacity: 0, scale: 0.88, filter: "blur(8px)" }}
        animate={{ opacity: 1, scale: 1, filter: "blur(0px)" }}
        exit={{ opacity: 0, scale: 0.96, transition: { duration: 0.1 } }}
        transition={still ? NONE : QUICK}
        onKeyDown={keys}
        onContextMenu={(e) => e.preventDefault()}
      >
        <input
          ref={field}
          aria-label="Find something to add"
          placeholder={at.t === undefined ? "Add at the playhead" : `Add at ${clock(at.t)}`}
          value={query}
          autoComplete="off"
          spellCheck={false}
          onChange={(e) => {
            setQuery(e.target.value);
            setLit(e.target.value.trim() ? 0 : -1);
          }}
        />
        <motion.div
          className="e-things e-scroll"
          variants={LIST}
          initial={still ? false : "off"}
          animate="on"
          onPointerLeave={() => setLit(-1)}
        >
          {all.map((t, k) => (
            <motion.button
              key={keyOf(t)}
              type="button"
              className={`e-thing${k === lit ? " lit" : ""}`}
              variants={TILE}
              onPointerEnter={() => !carry.isFar() && setLit(k)}
              onClick={() => void add(t)}
              {...carry.bind(t)}
            >
              <ThingArt of={t} pics={pics} />
              <strong>{t.name}</strong>
              <small>{t.hint}</small>
            </motion.button>
          ))}
          {!all.length && <p>Nothing by that name</p>}
        </motion.div>
        <button
          type="button"
          className="e-shelf-all"
          onClick={() => {
            shut();
            if (at.t !== undefined) p.onSeek(at.t);
            p.picks.openSection("effects");
          }}
        >
          All effects
          <IconChevronRight size={13} stroke={2.2} />
        </button>
      </motion.div>
      <Pulled carry={carry} art={(t) => <ThingArt of={t} pics={pics} />} />
    </>
  );
}

export function AddBox({ p }: { p: ShellProps }) {
  const { adding, closeAdd } = p.lineUi;
  return (
    <>
      {adding && (
        <div className="e-veil" onPointerDown={closeAdd} onContextMenu={(e) => e.preventDefault()} />
      )}
      <AnimatePresence>
        {adding && <Box key={`${adding.x},${adding.y},${adding.t}`} p={p} at={adding} />}
      </AnimatePresence>
    </>
  );
}
