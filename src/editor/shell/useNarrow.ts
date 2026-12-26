import { useSyncExternalStore } from "react";

const QUERY = "(max-width: 1099px)";
const list = () => (typeof matchMedia === "function" ? matchMedia(QUERY) : null);

function subscribe(fn: () => void) {
  const mq = list();
  mq?.addEventListener("change", fn);
  return () => mq?.removeEventListener("change", fn);
}

export const useNarrow = (): boolean =>
  useSyncExternalStore(
    subscribe,
    () => list()?.matches ?? false,
    () => false,
  );
