import { useEffect, useLayoutEffect, useRef, type KeyboardEvent, type RefObject } from "react";

const STOPS = "button:not(:disabled), input:not(:disabled), textarea:not(:disabled), [tabindex]";

const stopsIn = (box: HTMLElement) =>
  [...box.querySelectorAll<HTMLElement>(STOPS)].filter((el) => el.tabIndex >= 0);

export function useSheetKeys(
  box: RefObject<HTMLDivElement | null>,
  {
    here,
    onClose,
    onEnter,
    closeKey,
  }: { here: boolean; onClose: () => void; onEnter?: () => void; closeKey?: string },
) {
  const tabbed = useRef(false);
  const back = useRef<Element | null>(null);
  const close = useRef(onClose);
  close.current = onClose;

  useLayoutEffect(() => {
    if (!here) return;
    const el = box.current!;
    back.current = document.activeElement;
    (el.querySelector<HTMLElement>("[data-start] button") ?? el).focus({ preventScroll: true });
  }, [here, box]);

  useEffect(() => {
    if (!here) return;
    return () => {
      const el = back.current;
      if (el instanceof HTMLElement && el.isConnected) el.focus({ preventScroll: true });
    };
  }, [here]);

  useEffect(() => {
    if (!here) return;
    const stray = (e: globalThis.KeyboardEvent) => {
      if (box.current?.contains(document.activeElement)) return;
      box.current?.focus({ preventScroll: true });
      e.stopImmediatePropagation();
      if (e.key !== "Escape") return;
      e.preventDefault();
      close.current();
    };
    window.addEventListener("keydown", stray, true);
    return () => window.removeEventListener("keydown", stray, true);
  }, [here, box]);

  return (e: KeyboardEvent) => {
    const undo = !onEnter && (e.ctrlKey || e.metaKey);
    if (!undo) e.stopPropagation();
    if (e.defaultPrevented) return;
    if (e.key === "Escape" || e.key === closeKey) {
      e.preventDefault();
      if (!e.repeat) onClose();
    } else if (e.key === "Tab") {
      tabbed.current = true;
      const stops = stopsIn(box.current!);
      const at = stops.indexOf(document.activeElement as HTMLElement);
      const next = e.shiftKey ? (at <= 0 ? stops.length - 1 : null) : at === stops.length - 1 ? 0 : null;
      if (next === null) return;
      e.preventDefault();
      stops[next]?.focus();
    } else if (e.key === "Enter" && onEnter && !(tabbed.current && e.target instanceof HTMLButtonElement)) {
      e.preventDefault();
      if (!e.repeat) onEnter();
    }
  };
}
