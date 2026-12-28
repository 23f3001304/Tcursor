import { invoke } from "@tauri-apps/api/core";
import type { FilmObject } from "../objects/types";

// What is being done right now, and how much of it is done, from 0 to 1.
export interface Busy {
  line: string;
  part: number;
}

export interface ObjectsState {
  folder: string;
  // The ids of those whose shape is there.
  found: string[];
  now: (Busy & { id: string }) | null;
  // The ids of those that were not found, and why.
  trouble: [string, string][];
}

export interface Models {
  there: boolean;
  size: string;
  // What is still missing when some of it is there already.
  left: string | null;
}

export interface Lit {
  object: FilmObject;
  // Its shape as a white picture. A box has none, and neither has something that was not found.
  shape: string | null;
}

export const OBJECTS_NOW = "objects-now";
export const OBJECTS_FETCH = "objects-fetch";

export const objectsFind = (folder: string, objects: readonly FilmObject[], again: string | null = null) =>
  invoke<ObjectsState>("objects_find", { folder, objects, again });
export const objectsStop = () => invoke<void>("objects_stop");
export const objectsTidy = (folder: string, objects: readonly FilmObject[]) =>
  invoke<void>("objects_tidy", { folder, objects });
export const objectGlimpse = (folder: string, object: FilmObject, corners: boolean) =>
  invoke<Lit>("object_glimpse", { folder, object, corners });
export const objectsModels = () => invoke<Models>("objects_models");
export const objectsFetch = () => invoke<Models>("objects_fetch");
export const objectsRemove = () => invoke<Models>("objects_remove");
export const objectsFetchStop = () => invoke<void>("objects_fetch_stop");
