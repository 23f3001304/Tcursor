import { invoke } from "@tauri-apps/api/core";

export const targetThumbnail = (id: string, maxW: number) =>
  invoke<string | null>("target_thumbnail", { id, maxW });

// The live picture of a screen or a window. `lookNext` answers with a JPEG as soon as something in it
// changed, and with nothing once it is over. There is one at a time: a higher number ends the one before.
export const lookOpen = (id: number, target: string, maxW: number) =>
  invoke<void>("look_open", { id, target, maxW });
export const lookNext = (id: number) => invoke<ArrayBuffer>("look_next", { id });
export const lookStop = (id: number) => invoke<void>("look_stop", { id });
