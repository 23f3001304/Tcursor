import { invoke } from "@tauri-apps/api/core";

export interface RecentProject {
  folder: string;
  name: string;
  opened_unix_ms: number;
  duration_ms: number | null;
  poster: string | null;
}

export const listRecentProjects = () => invoke<RecentProject[]>("list_recent_projects");

// The folders of takes that a crash or a power cut ended, now openable. Each is told once.
export const recoverTakes = () => invoke<string[]>("recover_takes");
