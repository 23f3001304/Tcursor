import { useEffect } from "react";
import * as ipc from "../../../shared/ipc/make";
import type { MakeChange, MakeNow, MakePack, MakeService, MakeStatus } from "../../../shared/ipc/make";
import { store } from "./store";

const status = store<MakeStatus | null>(null);
// How far the fetching is. It goes on when the settings are closed.
const fetching = store<MakeNow | null>(null);

export const loadMaking = () => ipc.makeStatus().then(status.put);
export const chooseMaking = (change: MakeChange) => ipc.makeChoose(change).then(status.put);
export const setMakingKey = (of: MakeService, key: string) => ipc.makeSetKey(of, key).then(status.put);
export const removePack = (key: MakePack["key"]) => ipc.makeRemove(key).then(status.put);
export const stopFetching = ipc.makeFetchStop;

export async function fetchPack(key: MakePack["key"]): Promise<void> {
  const off = await ipc.onMakeFetch(fetching.put);
  fetching.put({ line: "Connecting", part: 0 });
  const work = ipc.makeFetch(key);
  void loadMaking().catch(() => {});
  try {
    status.put(await work);
  } catch (e) {
    await loadMaking().catch(() => {});
    throw e;
  } finally {
    off();
    fetching.put(null);
  }
}

export const useFetching = fetching.use;

export function useMakeStatus(): MakeStatus | null {
  useEffect(() => void loadMaking().catch(() => {}), []);
  return status.use();
}

export const canMake = (s: MakeStatus | null): boolean => !!s && (!s.no_picture || !s.no_model);
