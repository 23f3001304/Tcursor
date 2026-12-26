import { createContext, useContext, useSyncExternalStore, type RefObject } from "react";

export interface TimeStore {
  get: () => number;
  set: (ms: number) => void;
  subscribe: (fn: () => void) => () => void;
  ref: RefObject<number>;
}

export function createTimeStore(initial = 0): TimeStore {
  let now = initial;
  const subs = new Set<() => void>();
  return {
    get: () => now,
    set: (ms) => {
      if (ms === now) return;
      now = ms;
      for (const fn of [...subs]) fn();
    },
    subscribe: (fn) => {
      subs.add(fn);
      return () => void subs.delete(fn);
    },
    ref: {
      get current() {
        return now;
      },
    },
  };
}

const Time = createContext<TimeStore>(createTimeStore());

export const TimeProvider = Time.Provider;
export const useTimeStore = (): TimeStore => useContext(Time);

export function useTimeOf<T extends string | number | boolean | null | undefined>(
  read: (ms: number) => T,
): T {
  const store = useContext(Time);
  return useSyncExternalStore(store.subscribe, () => read(store.get()));
}

const same = (ms: number) => ms;
export const useTimeMs = (): number => useTimeOf(same);
