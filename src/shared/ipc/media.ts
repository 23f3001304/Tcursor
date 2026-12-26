import { invoke } from "@tauri-apps/api/core";

export interface AudioPeaks {
  per_sec: number;
  peaks: number[];
}

const LOUDEST = 255;

export const audioPeaks = async (folder: string, which: "system" | "mic"): Promise<AudioPeaks | null> => {
  const raw = await invoke<AudioPeaks>("audio_peaks", { folder, which });
  return raw.peaks.length ? { per_sec: raw.per_sec, peaks: raw.peaks.map((v) => v / LOUDEST) } : null;
};
