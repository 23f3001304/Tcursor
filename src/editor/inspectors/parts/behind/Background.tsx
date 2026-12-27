import type { Look, LookChange } from "../../../../shared/looks/types";
import { OneTone } from "../../free/look/Tones";
import { Share } from "../../free/parts/Share";
import { groundOf } from "./ground";

// One control for the flat colour behind words, wherever it comes from. Without one the picture is seen.
export function Background({ look, send }: { look: Look; send: (change: LookChange) => Promise<unknown> }) {
  const g = groundOf(look);
  if (!g) return null;
  return (
    <>
      <OneTone
        label="Background"
        tone={g.much > 0 ? g.tone : null}
        first={g.tone}
        none="None"
        onChange={(tone) => send(tone ? g.paint(tone) : g.set(0))}
      />
      {g.much > 0 && <Share label="Background opacity" value={g.much} onChange={(v) => send(g.set(v))} />}
    </>
  );
}
