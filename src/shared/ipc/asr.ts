import { invoke } from "@tauri-apps/api/core";
import type { ModelKey } from "./models";

export interface WhisperModelDto {
  id: string;
  label: string;
  bytes: number;
  installed: boolean;
  multilingual: boolean;
  // What it is called where models are downloaded.
  pack: ModelKey;
}

export const whisperModels = () => invoke<WhisperModelDto[]>("whisper_models");

export const transcribeProject = (folder: string) => invoke<void>("transcribe_project", { folder });

export interface AsrProgress {
  phase: "decode" | "transcribe";
  pct: number;
}
