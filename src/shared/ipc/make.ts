import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import type { Asset } from "./graphics";

export type MakeKind = "object" | "character" | "scene" | "texture" | "photo";

export interface MakeAsk {
  what: "picture" | "model";
  // The user's own words.
  say: string;
  kind: MakeKind;
  // Ids of assets it should look like. For a model, the picture it is made from.
  like?: string[];
  // The same number with the same words makes the same picture again.
  seed?: number;
}

export type MakeService = "google" | "openai" | "tripo" | "elevenlabs";

// What can be fetched for this computer.
export interface MakePack {
  key: "pictures" | "models" | "voices" | "expressive";
  size: string;
  // How much is still missing, or nothing when all of it is there.
  left: string;
  begun: boolean;
  busy: boolean;
}

export interface MakeStatus {
  pictures: "here" | "google" | "openai";
  models: "off" | "here" | "tripo";
  voices: "windows" | "here" | "elevenlabs" | "google";
  folder: string;
  // The services there is a key for.
  keys: MakeService[];
  packs: MakePack[];
  // Why it cannot be made now, if it cannot.
  no_picture: string | null;
  no_model: string | null;
  // The memory of the graphics card in MiB, where it can be told.
  card: { all: number; free: number } | null;
}

export interface MakeNow {
  line: string;
  // From 0 to 1.
  part: number;
}

export type MakeChange = Partial<Pick<MakeStatus, "pictures" | "models" | "voices" | "folder">>;

export const makeStatus = () => invoke<MakeStatus>("make_status");
export const makeChoose = (change: MakeChange) => invoke<MakeStatus>("make_choose", { change });
export const makeSetKey = (of: MakeService, key: string) => invoke<MakeStatus>("make_set_key", { of, key });

// Comes back when all of it is there, or when it was stopped.
export const makeFetch = (key: MakePack["key"]) => invoke<MakeStatus>("make_fetch", { key });
export const makeFetchStop = () => invoke<void>("make_fetch_stop");
export const makeRemove = (key: MakePack["key"]) => invoke<MakeStatus>("make_remove", { key });
export const onMakeFetch = (heard: (now: MakeNow) => void) =>
  listen<MakeNow>("make-fetch", (e) => heard(e.payload));

export const makeStart = (ask: MakeAsk) => invoke<Asset>("make_start", { ask });
export const makeStop = () => invoke<void>("make_stop");
export const onMakeNow = (heard: (now: MakeNow) => void) =>
  listen<MakeNow>("make-now", (e) => heard(e.payload));
