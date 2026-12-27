import { useEffect, useSyncExternalStore } from "react";
import {
  directorChoose,
  directorSetKey,
  directorStatus,
  type AiStatus,
  type AiWay,
} from "../../../shared/ipc/director";

export type Need = "key" | "agree" | "own";

let now: AiStatus | null = null;
const heard = new Set<() => void>();
const put = (next: AiStatus): AiStatus => {
  now = next;
  heard.forEach((f) => f());
  return next;
};
const hear = (f: () => void) => {
  heard.add(f);
  return () => void heard.delete(f);
};

export const aiStatus = () => (now ? Promise.resolve(now) : loadAi());
export const loadAi = () => directorStatus().then(put);
export const chooseAi = (change: { way?: AiWay; model?: string; agreed?: boolean }) =>
  directorChoose(change).then(put);
export const setAiKey = (key: string) => directorSetKey(key).then(put);

export function useAiStatus(): AiStatus | null {
  useEffect(() => void loadAi().catch(() => {}), []);
  return useSyncExternalStore(hear, () => now);
}

// What stands between a request and an answer, if anything does.
export function needOf(s: AiStatus): Need | null {
  if (s.way === "local") return null;
  if (s.way === "key" && !s.key) return "key";
  if (!s.agreed) return "agree";
  return s.way === "own" ? "own" : null;
}

export function wayName(s: AiStatus): string {
  const model = s.models.find((m) => m.id === s.model)?.name ?? s.model;
  switch (s.way) {
    case "own":
      return "Your own Claude";
    case "local":
      return "The AI on this computer";
    case "cli":
      return `Claude Code, ${model}`;
    case "key":
      return s.key ? `Claude ${model}` : "Claude is not set up yet";
  }
}
