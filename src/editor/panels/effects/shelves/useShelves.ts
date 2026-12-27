import { useCallback, useEffect, useRef, useState, type RefObject } from "react";
import { SHELVES, type ShelfKey } from "./shelves";

const UNDER_BAR = 72;
const SETTLED_MS = 140;

interface Edge {
  key: ShelfKey;
  top: number;
}

// The one you are looking at: the last that has reached the bar, and the last of all at the very end.
export function inView(edges: readonly Edge[], line: number, atEnd: boolean): ShelfKey {
  if (atEnd && edges.length) return edges[edges.length - 1].key;
  return edges.filter((e) => e.top <= line).pop()?.key ?? SHELVES[0].value;
}

let wanted: ShelfKey | null = null;
// From another page: the Effects page begins there the next time it opens.
export const beginAt = (key: ShelfKey): void => void (wanted = key);

const slow = () => !matchMedia("(prefers-reduced-motion: reduce)").matches;

export function useShelves(page: RefObject<HTMLElement | null>): {
  here: ShelfKey;
  goTo: (key: ShelfKey) => void;
} {
  const [here, setHere] = useState<ShelfKey>(SHELVES[0].value);
  const going = useRef(false);

  useEffect(() => {
    const roll = page.current?.closest<HTMLElement>(".e-roll");
    if (!roll) return;
    let frame = 0;
    let settled = 0;
    const look = () => {
      frame = 0;
      if (going.current) return;
      const edges = [...roll.querySelectorAll<HTMLElement>("[data-shelf]")].map((el) => ({
        key: el.dataset.shelf as ShelfKey,
        top: el.getBoundingClientRect().top,
      }));
      if (!edges.length) return;
      const atEnd = roll.scrollTop > 0 && roll.scrollTop + roll.clientHeight >= roll.scrollHeight - 2;
      setHere(inView(edges, roll.getBoundingClientRect().top + UNDER_BAR, atEnd));
    };
    const onScroll = () => {
      frame ||= requestAnimationFrame(look);
      clearTimeout(settled);
      settled = window.setTimeout(() => {
        going.current = false;
        look();
      }, SETTLED_MS);
    };
    roll.addEventListener("scroll", onScroll, { passive: true });
    return () => {
      roll.removeEventListener("scroll", onScroll);
      cancelAnimationFrame(frame);
      clearTimeout(settled);
    };
  }, [page]);

  const goTo = useCallback(
    (key: ShelfKey, glide = slow()) => {
      setHere(key);
      going.current = true;
      page.current
        ?.querySelector(`[data-shelf="${key}"]`)
        ?.scrollIntoView({ block: "start", behavior: glide ? "smooth" : "auto" });
    },
    [page],
  );
  useEffect(() => {
    if (wanted) goTo(wanted, false);
    wanted = null;
  }, [goTo]);
  return { here, goTo };
}
