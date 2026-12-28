import { invoke } from "@tauri-apps/api/core";
import type { Art, ArtChange } from "../art/types";
import type { Area } from "./looks";
import type { MakeAsk } from "./make";

export const graphicTry = (art: Art, change: ArtChange) => invoke<Art>("graphic_try", { art, change });

export const graphicArea = (art: Art, page: [number, number], window: [number, number]) =>
  invoke<Area>("graphic_area", { art, page, window });

// A sign with its outlines in a square of 24 units. One whose name ends in "-filled" is a solid shape, the others
// are lines two units wide with round ends.
export interface Sign {
  name: string;
  lines: string[];
}

export const graphicIcons = (words: string) => invoke<Sign[]>("graphic_icons", { words });

export interface Asset {
  id: string;
  name: string;
  // A model is a 3D file: a character, a product or a scene.
  kind: "picture" | "moving" | "drawing" | "model";
  size: [number, number];
  frames: number;
  fps: number;
  // The names of its parts, for a drawing or a model.
  parts: string[];
  // The movements a model brings along.
  moves: string[];
  from: string;
  added_ms: number;
  // Of something that TCursor made: from which words, and with what.
  made?: { ask: MakeAsk; by: string };
  // A small picture of it, if a file shows one. Others are drawn with `assetStill`.
  thumb: string | null;
}

// What the user keeps for graphics, the newest first. A film has its own copy of what it uses.
export const assetList = () => invoke<Asset[]>("asset_list");
// The photographs that come with TCursor.
export const assetPhotos = () => invoke<Asset[]>("asset_photos");
export const assetAdd = (path: string) => invoke<Asset>("asset_add", { path });

// Files from the desktop arrive without their paths, so their bytes are sent. All of one drop belong together: a
// model needs what lies beside it.
export async function assetDrop(files: readonly File[]): Promise<{ assets: Asset[]; missed: string | null }> {
  const batch = crypto.randomUUID().replace(/-/g, "");
  for (const [i, file] of files.entries()) {
    const headers = { batch, nth: String(i) };
    await invoke<void>("asset_lay", new Uint8Array(await file.arrayBuffer()), { headers });
  }
  return invoke("asset_dropped", { batch, names: files.map((f) => f.name) });
}

export const assetKeep = (art: Art, name: string) => invoke<Asset>("asset_keep", { art, name });
export const assetRename = (id: string, name: string) => invoke<Asset>("asset_rename", { id, name });
export const assetRemove = (id: string) => invoke<void>("asset_remove", { id });

export const ASSET_FILES = [
  ...["png", "jpg", "jpeg", "webp", "bmp", "svg"],
  ...["gif", "apng", "webm", "mov", "mp4"],
  ...["glb", "gltf", "obj"],
];
