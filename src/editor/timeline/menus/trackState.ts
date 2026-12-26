import type { ShellProps } from "../../shell/shellProps";
import type { TrackId } from "../model/blocks";

export const canHide = (id: TrackId): boolean => id === "mic" || id === "system" || id === "caption";

export function setShown(p: ShellProps, id: TrackId, shown: boolean): void {
  const { settings } = p.doc;
  if (id === "caption")
    p.saveDocSettings({ ...settings, captions: { ...settings.captions, enabled: shown } });
  else if (id === "mic") p.saveDocSettings({ ...settings, audio_mic_volume: shown ? 1 : 0 });
  else if (id === "system") p.saveDocSettings({ ...settings, audio_sys_volume: shown ? 1 : 0 });
}

export function setVolume(p: ShellProps, id: "mic" | "system", volume: number): void {
  const { settings } = p.doc;
  p.saveDocSettings({ ...settings, [id === "mic" ? "audio_mic_volume" : "audio_sys_volume"]: volume });
}
