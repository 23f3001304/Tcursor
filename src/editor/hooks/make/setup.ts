import { useEffect } from "react";
import * as ipc from "../../../shared/ipc/make";
import type { MakeChange, MakeService, MakeStatus } from "../../../shared/ipc/make";
import { useReady } from "../models/models";
import { store } from "./store";

const status = store<MakeStatus | null>(null);

export const loadMaking = () => ipc.makeStatus().then(status.put);
export const chooseMaking = (change: MakeChange) => ipc.makeChoose(change).then(status.put);
export const setMakingKey = (of: MakeService, key: string) => ipc.makeSetKey(of, key).then(status.put);

export function useMakeStatus(): MakeStatus | null {
  const ready = useReady();
  useEffect(() => void loadMaking().catch(() => {}), [ready]);
  return status.use();
}

export const canMake = (s: MakeStatus | null): boolean => !!s && (!s.no_picture || !s.no_model);
