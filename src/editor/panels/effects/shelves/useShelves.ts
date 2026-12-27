import { useCallback, useEffect, useRef, useState, type RefObject } from "react";

const UNDER_BAR = 72;
const SETTLED_MS = 140;

interface Edge<K> {
  key: K;
  top: number;
}

// The one you are looking at: the last that has reached the bar, and the last of all at the very end.
export function inView<K extends string>(
  edges: readonly Edge<K>[],
  line: number,
  atEnd: boolean,
  first: K,
): K {
  if (atEnd && edges.length) return edges[edges.length - 1].key;
  return edges.filter((e) => e.top <= line).pop()?.key ?? first;
}

let wanted: string | null = null;
// From another page: the page with this shelf begins there the next time it opens.
export const beginAt = (key: string): void => void (wanted = key);

const slow = () => !matchMedia("(prefers-reduced-motion: reduce)").matches;

export function useShelves<K extends string>(
  page: RefObject<HTMLElement | null>,
  first: K,
): {
  here: K;
  goTo: (key: K) => void;
} {
  const [here, setHere] = useState<K>(first);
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
        key: el.dataset.shelf as K,
        top: el.getBoundingClientRect().top,
      }));
      if (!edges.length) return;
      const atEnd = roll.scrollTop > 0 && roll.scrollTop + roll.clientHeight >= roll.scrollHeight - 2;
      setHere(inView(edges, roll.getBoundingClientRect().top + UNDER_BAR, atEnd, first));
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
  }, [page, first]);

  const goTo = useCallback(
    (key: K, glide = slow()) => {
      setHere(key);
      going.current = true;
      page.current
        ?.querySelector(`[data-shelf="${key}"]`)
        ?.scrollIntoView({ block: "start", behavior: glide ? "smooth" : "auto" });
    },
    [page],
  );
  useEffect(() => {
    if (wanted) goTo(wanted as K, false);
    wanted = null;
  }, [goTo]);
  return { here, goTo };
}
