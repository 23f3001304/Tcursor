import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import type { EditDoc } from "../edit";
import { toAiError, type AiAsk } from "../aiRun";

export type AiWay = "key" | "own" | "local" | "cli";

export interface AiStatus {
  way: AiWay;
  model: string;
  agreed: boolean;
  developer: boolean;
  key: boolean;
  models: { id: string; name: string; say: string }[];
  mcp_line: string;
}

export type StepBlockKind =
  | "zoom"
  | "cut"
  | "speed"
  | "clip"
  | "layout"
  | "text"
  | "caption"
  | "look"
  | "mark"
  | "camera"
  | "sound"
  | "voice"
  | "music";

export interface StepBlock {
  kind: StepBlockKind;
  id: string;
  from: number;
  to: number;
  layer: number;
  name: string;
}

export interface PlanStep {
  id: string;
  why: string;
  what: string;
  at_ms: number;
  acts: unknown[];
  blocks: StepBlock[];
}

export interface DirectorPlan {
  steps: PlanStep[];
  note: string;
  // Pages of the storyboard, as addresses that hold the picture.
  sketch?: string[];
}

export const directorStatus = () => invoke<AiStatus>("director_status");
export const directorChoose = (change: { way?: AiWay; model?: string; agreed?: boolean }) =>
  invoke<AiStatus>("director_choose", { change });
export const directorSetKey = (key: string) => invoke<AiStatus>("director_set_key", { key });
export const directorRun = (folder: string, ask: AiAsk) =>
  invoke<DirectorPlan>("director_run", { folder, ask }).catch((e: unknown) => {
    throw toAiError(e);
  });
export const directorStop = (folder: string) => invoke<void>("director_stop", { folder });
export const directorKeep = (folder: string, plan: DirectorPlan, off: string[]) =>
  invoke<{ doc: EditDoc; lost: string[] }>("director_keep", { folder, plan, off });
export const directorWaiting = (folder: string) =>
  invoke<DirectorPlan | null>("director_waiting", { folder });
export const directorDropWaiting = (folder: string) => invoke<void>("director_drop_waiting", { folder });
export const onDirectorNow = (heard: (now: { folder: string; line: string }) => void) =>
  listen<{ folder: string; line: string }>("director-now", (e) => heard(e.payload));
export const onDirectorSketch = (seen: (now: { folder: string; pages: string[] }) => void) =>
  listen<{ folder: string; pages: string[] }>("director-sketch", (e) => seen(e.payload));
