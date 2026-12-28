import { useSyncExternalStore } from "react";

// One value that is the same on every page.
export function store<T>(first: T) {
  let now = first;
  const heard = new Set<() => void>();
  const hear = (call: () => void): (() => void) => {
    heard.add(call);
    return () => void heard.delete(call);
  };
  const get = (): T => now;
  return {
    get,
    put(next: T): T {
      now = next;
      heard.forEach((call) => call());
      return next;
    },
    use: (): T => useSyncExternalStore(hear, get),
  };
}
