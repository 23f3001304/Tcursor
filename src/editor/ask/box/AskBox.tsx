import { useEffect, useMemo, useRef, useState, type KeyboardEvent, type ReactNode } from "react";
import { AnimatePresence, motion, useReducedMotion } from "motion/react";
import { IconArrowUp, IconSearch, IconX } from "@tabler/icons-react";
import { Btn } from "../../controls/Controls";
import { NONE, QUICK, SOFT } from "../../controls/springs";
import type { ShellProps } from "../../shell/shellProps";
import { askError } from "./askError";
import { PlanCard } from "./PlanCard";
import { askRows, type AskRow } from "./rows";
import "./ask.css";

const SWAP = {
  initial: { opacity: 0, y: 8 },
  animate: { opacity: 1, y: 0 },
  exit: { opacity: 0, y: -8, transition: { duration: 0.08 } },
};
const NO_ROWS: AskRow[] = [];

export function AskBox({ p }: { p: ShellProps }) {
  const { plan } = p;
  const still = useReducedMotion();
  const field = useRef<HTMLInputElement>(null);
  const [query, setQuery] = useState("");
  const [open, setOpen] = useState(false);
  const [lit, setLit] = useState(0);
  const sent = useRef(false);
  const { picked } = p.picks;
  const busy = plan.phase === "asking";
  const offer = plan.rows;
  const rows = open && !busy && !offer ? askRows(p, query) : NO_ROWS;
  const said = useMemo<[string, string] | null>(
    () => (plan.error ? askError(plan.error) : plan.note && !offer ? [plan.note, ""] : null),
    [plan.error, plan.note, offer],
  );

  useEffect(() => {
    if (!offer) return;
    setQuery("");
    setOpen(false);
  }, [offer]);

  const leave = () => {
    setQuery("");
    setOpen(false);
    field.current?.blur();
  };
  const go = (row: AskRow | undefined) => {
    if (!row) return;
    const keep = row.id === "ask" || !query.trim();
    if (keep) setQuery(row.id === "ask" ? query.trim() : row.label);
    else setQuery("");
    setOpen(false);
    field.current?.blur();
    sent.current = true;
    row.run();
  };
  useEffect(() => {
    if (!sent.current || open || plan.phase !== "") return;
    sent.current = false;
    if (!said) setQuery("");
  }, [plan.phase, open]); // eslint-disable-line react-hooks/exhaustive-deps

  const keys = (e: KeyboardEvent) => {
    if (e.key === "Escape") {
      plan.quietDown();
      leave();
    } else if (e.key === "ArrowDown" || e.key === "ArrowUp")
      setLit((k) => (k + (e.key === "ArrowDown" ? 1 : -1) + rows.length) % Math.max(1, rows.length));
    else if (e.key === "Enter") go(rows[Math.min(lit, rows.length - 1)]);
    else return;
    e.preventDefault();
    e.stopPropagation();
  };
  const hint = picked?.same && picked.first.kind !== "cut" && picked.first.kind !== "clip";
  const up = (key: string, className: string, inner: ReactNode) => (
    <motion.div
      key={key}
      className={`e-ideas ${className}`}
      initial={still ? false : { opacity: 0, y: 10, scale: 0.97 }}
      animate={{ opacity: 1, y: 0, scale: 1 }}
      exit={{ opacity: 0, y: 6, transition: { duration: 0.1 } }}
      transition={still ? NONE : QUICK}
    >
      {inner}
    </motion.div>
  );

  return (
    <div className={`e-ask${open ? " open" : ""}${busy ? " busy" : ""}${offer ? " offer" : ""}`}>
      <AnimatePresence mode="popLayout" initial={false}>
        {offer ? (
          <motion.div key="offer" className="e-ask-bar" {...(still ? {} : SWAP)} transition={SOFT}>
            <span>{offer.length > 1 ? `${offer.length} suggestions` : offer[0].name}</span>
            <Btn onClick={plan.drop}>Discard</Btn>
            <Btn
              kind="solid"
              disabled={plan.phase === "keeping" || plan.skipped.size === offer.length}
              onClick={() => void plan.keep()}
            >
              Keep
            </Btn>
          </motion.div>
        ) : (
          <motion.div key="ask" className="e-ask-bar" {...(still ? {} : SWAP)} transition={SOFT}>
            <IconSearch size={16} stroke={1.9} />
            <input
              ref={field}
              id="e-ask"
              aria-label="Ask for a change, or find anything"
              placeholder={
                hint
                  ? `Change ${picked.hits.length > 1 ? "these" : "this"} ${picked.label.toLowerCase()}`
                  : "Ask, or find anything"
              }
              value={query}
              disabled={busy}
              autoComplete="off"
              spellCheck={false}
              onFocus={() => {
                setOpen(true);
                setLit(0);
                plan.quietDown();
              }}
              onBlur={() => setOpen(false)}
              onChange={(e) => {
                setQuery(e.target.value);
                setLit(0);
              }}
              onKeyDown={keys}
            />
            {busy ? (
              <>
                <em>Looking</em>
                <Btn label="Stop looking" icon={<IconX size={16} />} onClick={plan.drop} />
              </>
            ) : open && query.trim() ? (
              <span onPointerDown={(e) => e.preventDefault()}>
                <Btn
                  kind="solid"
                  label="Ask"
                  icon={<IconArrowUp size={16} stroke={2.4} />}
                  onClick={() => go(askRows(p, query).find((r) => r.id === "ask"))}
                />
              </span>
            ) : (
              !open && !query && <kbd>Ctrl K</kbd>
            )}
          </motion.div>
        )}
      </AnimatePresence>
      <AnimatePresence>
        {rows.length > 0 &&
          up(
            "rows",
            "",
            rows.map((r, k) => (
              <button
                key={r.id}
                type="button"
                tabIndex={-1}
                className={`e-menu-row${k === lit ? " lit" : ""}`}
                onPointerEnter={() => setLit(k)}
                onPointerDown={(e) => e.preventDefault()}
                onClick={() => go(r)}
              >
                <span className="ic">{r.icon}</span>
                <span className="name">{r.label}</span>
                {r.more && <small>{r.more}</small>}
              </button>
            )),
          )}
        {offer && (offer.length > 1 || plan.note) && up("plan", "plan", <PlanCard plan={plan} />)}
        {said &&
          !open &&
          up(
            "said",
            "said",
            <div role="status">
              <span>
                <b>{said[0]}</b>
                {said[1] && <small>{said[1]}</small>}
              </span>
              <Btn label="Close" icon={<IconX size={16} />} onClick={plan.quietDown} />
            </div>,
          )}
      </AnimatePresence>
    </div>
  );
}
