import { useEffect, useSyncExternalStore } from "react";
import * as ipc from "../../../shared/ipc/graphics";
import type { Asset } from "../../../shared/ipc/graphics";

// The photographs that come with TCursor never change, so they are asked for once.
let all: readonly Asset[] = [];
let asked = false;
const listeners = new Set<() => void>();

const subscribe = (call: () => void): (() => void) => {
  listeners.add(call);
  return () => void listeners.delete(call);
};

async function load(): Promise<void> {
  if (asked) return;
  asked = true;
  const got = await ipc.assetPhotos().catch(() => null);
  if (!got) {
    asked = false;
    return;
  }
  all = got;
  listeners.forEach((call) => call());
}

export function usePhotos(): readonly Asset[] {
  useEffect(() => void load(), []);
  return useSyncExternalStore(subscribe, () => all);
}
