import { IconX } from "@tabler/icons-react";
import { entryOf } from "../../../../shared/looks/catalog";
import { titleOf } from "../../../../shared/looks/look";
import { Item } from "../../../controls/Controls";
import { Glyph, type Mark } from "../../../shell/glyphs/Glyph";
import type { ShellProps } from "../../../shell/shellProps";

interface Row {
  id: string;
  mark: Mark;
  name: string;
  pick?: () => void;
  off: () => void;
}

export function WholeList({ p, spotlightOff }: { p: ShellProps; spotlightOff: () => void }) {
  const rows: Row[] = p.doc.looks
    .filter((k) => k.whole)
    .map((k) => ({
      id: k.id,
      mark: entryOf(k.look)?.group ?? "effects",
      name: titleOf(k),
      pick: () => p.picks.pick([k.id]),
      off: () => void p.edits.remove([k.id]),
    }));
  if (p.doc.settings.clickfx.spotlight)
    rows.push({ id: "spotlight", mark: "spotlight", name: "Spotlight", off: spotlightOff });
  if (!rows.length) return null;
  return (
    <Item>
      <h3>On for the whole video</h3>
      <div className="e-ons" role="group" aria-label="On for the whole video">
        {rows.map((r) => {
          const inside = (
            <>
              <Glyph of={r.mark} size={16} />
              <span>{r.name}</span>
            </>
          );
          return (
            <div key={r.id} className={p.sel === r.id ? "on" : undefined}>
              {r.pick ? (
                <button type="button" title={`Change ${r.name}`} onClick={r.pick}>
                  {inside}
                </button>
              ) : (
                <span>{inside}</span>
              )}
              <button
                type="button"
                className="off"
                aria-label={`Turn off ${r.name}`}
                title="Turn off"
                onClick={r.off}
              >
                <IconX size={14} stroke={2} />
              </button>
            </div>
          );
        })}
      </div>
    </Item>
  );
}
