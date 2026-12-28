import type { ItemProps } from "../../inspectors/parts/item";
import { MusicInspector } from "../../inspectors/sound/MusicInspector";
import { SoundInspector } from "../../inspectors/sound/SoundInspector";
import { VoiceInspector } from "../../inspectors/sound/VoiceInspector";
import type { SelectedClip } from "../../model/selected";
import type { ShellProps } from "../shellProps";

// The page of a picked effect, of music, or of something that was said.
export function SoundPages({
  p,
  hit,
  ...base
}: ItemProps & { p: ShellProps; hit: Extract<SelectedClip, { sound: unknown }> }) {
  const all = { ...base, sound: hit.sound, onRemove: () => void p.edits.remove() };
  switch (hit.kind) {
    case "music":
      return <MusicInspector {...all} now={() => p.timeMsRef.current} />;
    case "voice":
      return <VoiceInspector {...all} folder={p.folder} run={(op) => void p.applyOp(op)} />;
    default:
      return <SoundInspector {...all} volume={p.volume / 100} playing={p.playing} />;
  }
}
