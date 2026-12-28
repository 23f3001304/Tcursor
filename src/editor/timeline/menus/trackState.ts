import type { ShellProps } from "../../shell/shellProps";
import { oneOp } from "../model/blockOps";
import type { Block, TrackId } from "../model/blocks";

const CAN_HIDE: ReadonlySet<TrackId> = new Set(["mic", "system", "caption", "voice", "sound", "music"]);
export const canHide = (id: TrackId): boolean => CAN_HIDE.has(id);

export function allMuted(blocks: readonly Block[], id: TrackId): boolean {
  const mine = blocks.filter((b) => b.track === id);
  return mine.length > 0 && mine.every((b) => b.muted);
}

export function setShown(p: ShellProps, id: TrackId, shown: boolean): void {
  const { settings } = p.doc;
  if (id === "caption")
    p.saveDocSettings({ ...settings, captions: { ...settings.captions, enabled: shown } });
  else if (id === "mic") p.saveDocSettings({ ...settings, audio_mic_volume: shown ? 1 : 0 });
  else if (id === "system") p.saveDocSettings({ ...settings, audio_sys_volume: shown ? 1 : 0 });
  else {
    const mine = p.edits.blocks().filter((b) => b.track === id);
    void p.edits.run(oneOp(mine.map((b) => ({ op: "update_sound", id: b.id, muted: !shown }))));
  }
}

export function setVolume(p: ShellProps, id: "mic" | "system", volume: number): void {
  const { settings } = p.doc;
  p.saveDocSettings({ ...settings, [id === "mic" ? "audio_mic_volume" : "audio_sys_volume"]: volume });
}
