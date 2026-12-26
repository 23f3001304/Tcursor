import { invoke } from "@tauri-apps/api/core";

export const targetThumbnail = (id: string, maxW: number) =>
  invoke<string | null>("target_thumbnail", { id, maxW });
