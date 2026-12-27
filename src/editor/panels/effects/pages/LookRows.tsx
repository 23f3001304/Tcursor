import { IconChevronRight } from "@tabler/icons-react";
import { entryOf, lookName } from "../../../../shared/looks/catalog";
import { wholeIn, wholeOf } from "../../../../shared/looks/look";
import { SwitchRow } from "../../../controls/Controls";
import type { ShellProps } from "../../../shell/shellProps";
import { beginAt } from "../shelves/useShelves";

const WAVES = "living-waves";

export function ClickLookRow({ p }: { p: ShellProps }) {
  const on = wholeIn(p.doc.looks, "click");
  const more = on.length > 1 ? ` and ${on.length - 1} more` : "";
  return (
    <button
      type="button"
      className="e-picker-btn"
      title="Water, glass, ink and more, on every click"
      onClick={() => {
        beginAt("clicks");
        p.picks.openSection("effects");
      }}
    >
      <span>{`Click effect: ${on.length ? lookName(on[0].look) + more : "None"}`}</span>
      <IconChevronRight size={14} stroke={2.4} />
    </button>
  );
}

export function WavesRow({ p }: { p: ShellProps }) {
  const on = wholeOf(p.doc.looks, WAVES).map((k) => k.id);
  return (
    <SwitchRow
      label={entryOf(WAVES)!.name}
      hint="Waves behind the window"
      on={on.length > 0}
      onChange={(want) => void (want ? p.edits.looks.add(WAVES) : p.edits.remove(on))}
    />
  );
}
