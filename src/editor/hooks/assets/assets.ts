import { useEffect, useSyncExternalStore } from "react";
import type { Art } from "../../../shared/art/types";
import * as ipc from "../../../shared/ipc/graphics";
import type { Asset } from "../../../shared/ipc/graphics";

// What the user keeps for graphics is the same on every page, so all of them read this one list.
let all: readonly Asset[] = [];
const listeners = new Set<() => void>();

function put(next: readonly Asset[]): void {
  all = next;
  listeners.forEach((call) => call());
}

const subscribe = (call: () => void): (() => void) => {
  listeners.add(call);
  return () => void listeners.delete(call);
};

export const assetsNow = (): readonly Asset[] => all;

export async function loadAssets(): Promise<void> {
  const got = await ipc.assetList().catch(() => null);
  if (got) put(got);
}

// Puts one on top of the list, also one that is on it already.
export const putAsset = (a: Asset): Asset => {
  put([a, ...all.filter((o) => o.id !== a.id)]);
  return a;
};

export const addAsset = async (path: string): Promise<Asset> => putAsset(await ipc.assetAdd(path));

// Gives back why something was left out, if anything was.
export async function dropAssets(files: readonly File[]): Promise<string | null> {
  const { assets, missed } = await ipc.assetDrop(files);
  assets.forEach(putAsset);
  return missed;
}

export const keepGraphic = async (art: Art, name: string): Promise<Asset> =>
  putAsset(await ipc.assetKeep(art, name));

export async function renameAsset(id: string, name: string): Promise<void> {
  const a = await ipc.assetRename(id, name);
  put(all.map((o) => (o.id === id ? a : o)));
}

export async function removeAsset(id: string): Promise<void> {
  await ipc.assetRemove(id);
  put(all.filter((o) => o.id !== id));
}

export function useAssets(): readonly Asset[] {
  useEffect(() => void loadAssets(), []);
  return useSyncExternalStore(subscribe, assetsNow);
}
