import type { EffectRegion } from "../../../shared/edit";
import type { MenuRow } from "../../menu/types";
import { Glyph } from "../../shell/glyphs/Glyph";
import type { ShellProps } from "../../shell/shellProps";

export function swapMask(p: ShellProps, e: EffectRegion, now: "blur" | "pixelate"): MenuRow {
  const kind = now === "blur" ? "pixelate" : "blur";
  return {
    label: kind === "blur" ? "Blur instead" : "Use squares instead",
    icon: <Glyph of={kind} size={17} />,
    run: () =>
      void p.edits.addRun(
        { op: "add_effect", kind, start_ms: e.start_ms, end_ms: e.end_ms, layer: e.layer },
        {
          from: p.picks.from,
          after: (id) => [
            {
              op: "update_effect",
              id,
              rect: e.rect,
              strength: e.strength,
              feather: e.feather,
              roundness: e.roundness,
              fade_in_ms: e.fade_in_ms,
              fade_out_ms: e.fade_out_ms,
            },
            { op: "remove_effect", id: e.id },
          ],
        },
      ),
  };
}
