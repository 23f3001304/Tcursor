import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";

// What can be downloaded for this computer. All of it is optional.
export type ModelKey =
  | "finding"
  | "captions-tiny-en"
  | "captions-base-en"
  | "captions-small-en"
  | "captions-base"
  | "pictures"
  | "voices"
  | "expressive"
  | "models"
  | "eyes"
  | "eyes-large";

export type ModelState = "missing" | "part" | "waiting" | "fetching" | "failed" | "ready";

export interface ModelLine {
  key: ModelKey;
  bytes: number;
  // How much of it is there.
  have: number;
  state: ModelState;
  // Why it failed.
  why: string;
}

export interface Models {
  // Of two answers the one with the higher number knows more.
  nth: number;
  packs: ModelLine[];
  folder: string;
  // What is free on the disk of the folder, in bytes, and on the graphics card, in MiB.
  free: number | null;
  card: { all: number; free: number } | null;
  moving: boolean;
  // Why the folder could not be moved.
  why: string;
}

// How far the one is that comes right now, from 0 to 1. The moving to another folder is told as "folder".
export interface ModelsFar {
  key: ModelKey | "folder";
  far: number;
}

export const modelsAll = () => invoke<Models>("models_all");
export const modelsFetch = (key: ModelKey) => invoke<Models>("models_fetch", { key });
export const modelsStop = (key: ModelsFar["key"]) => invoke<Models>("models_stop", { key });
export const modelsRemove = (key: ModelKey) => invoke<Models>("models_remove", { key });
export const modelsMove = (folder: string) => invoke<Models>("models_move", { folder });
export const onModels = (heard: (all: Models) => void) =>
  listen<Models>("models-now", (e) => heard(e.payload));
export const onModelsFar = (heard: (far: ModelsFar) => void) =>
  listen<ModelsFar>("models-far", (e) => heard(e.payload));
