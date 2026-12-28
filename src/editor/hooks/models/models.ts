import { useEffect } from "react";
import * as ipc from "../../../shared/ipc/models";
import type { ModelKey, ModelLine, Models, ModelsFar } from "../../../shared/ipc/models";
import { store } from "../make/store";

// It goes on when the page that asked is closed, so every page hears about it here.
const all = store<Models | null>(null);
const far = store<ModelsFar | null>(null);
let hears = false;

function put(next: Models): Models {
  const now = all.get();
  if (now && now.nth >= next.nth) return now;
  if (!next.moving && next.packs.every((p) => p.state !== "fetching")) far.put(null);
  all.put(next);
  return next;
}

// There is nobody to ask in a page that is shown outside of the app.
const quiet = (work: Promise<unknown>) => void work.catch(() => {});

function hear() {
  if (!hears) {
    hears = true;
    quiet(ipc.onModels(put));
    quiet(ipc.onModelsFar(far.put));
  }
  quiet(ipc.modelsAll().then(put));
}

export const fetchModel = (key: ModelKey) => ipc.modelsFetch(key).then(put);
export const stopModel = (key: ModelsFar["key"]) => ipc.modelsStop(key).then(put);
export const removeModel = (key: ModelKey) => ipc.modelsRemove(key).then(put);
export const moveModels = (folder: string) => ipc.modelsMove(folder).then(put);

export function useModels(): Models | null {
  useEffect(hear, []);
  return all.use();
}

export const useModel = (key: ModelKey): ModelLine | undefined =>
  useModels()?.packs.find((p) => p.key === key);

export const useFar = far.use;

// Which ones are there, as one text that changes when they do.
export const useReady = (): string =>
  (useModels()?.packs ?? [])
    .filter((p) => p.state === "ready")
    .map((p) => p.key)
    .join();
