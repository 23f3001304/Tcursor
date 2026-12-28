import { IconLayoutGrid } from "@tabler/icons-react";
import { assetsNow } from "../../../hooks/assets/assets";
import type { MenuRow } from "../../../menu/types";
import { Glyph } from "../../../shell/glyphs/Glyph";
import type { ShellProps } from "../../../shell/shellProps";
import { assetThing, GRAPHIC_THINGS } from "../../model/graphicThings";
import { wantsWords } from "../../model/lookThings";
import type { Thing } from "../../model/things";
import { icon } from "../parts";

const FEW = ["big-number", "stat-row", "bars", "line", "steps", "flow", "small-share"];
const MOST_OWN = 4;

// What the user brought stands first. The few are in sight, all the others answer to their name.
export function addGraphic(p: ShellProps, t: number): MenuRow {
  const row = (thing: Thing): MenuRow => ({
    label: thing.name,
    icon: <Glyph of="graphics" size={17} />,
    more: thing.hint,
    run: () => void p.edits.add(thing, t).then((ids) => ids.length && wantsWords(thing) && p.focusWords()),
  });
  const own = assetsNow().map(assetThing);
  const few = FEW.map((key) => GRAPHIC_THINGS.find((g) => g.art!.like === key)!);
  return {
    label: "Add a graphic",
    icon: <Glyph of="graphics" size={17} />,
    sub: [
      ...own.slice(0, MOST_OWN).map(row),
      ...(own.length ? ["-" as const] : []),
      ...few.map(row),
      "-",
      {
        label: "All graphics…",
        icon: icon(IconLayoutGrid),
        run: () => {
          p.onSeek(t);
          p.picks.openSection("graphics");
        },
      },
    ],
    rest: [...own.slice(MOST_OWN), ...GRAPHIC_THINGS.filter((g) => !few.includes(g))].map(row),
  };
}
