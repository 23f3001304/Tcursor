import { IconLayoutGrid } from "@tabler/icons-react";
import type { Rect4 } from "../../../../shared/edit";
import { entryOf, groupName, LOOKS, type LookEntry } from "../../../../shared/looks/catalog";
import { FREE_TEXT } from "../../../../shared/words/words";
import type { MenuRow } from "../../../menu/types";
import { Glyph } from "../../../shell/glyphs/Glyph";
import type { ShellProps } from "../../../shell/shellProps";
import { lookThing, MIX_THINGS, READY_THINGS, TEXT_THINGS, wantsWords } from "../../model/lookThings";
import { thingOf, type Thing } from "../../model/things";
import { icon } from "../parts";

const FEW = ["tilt", "close-up", "circle", "word-by-word", "big-number", "sunlight", "confetti"];
const FEW_AT = ["circle", "arrow", "target", "highlighter", "callout", "colour-pop", "lift"];

const where = (e: LookEntry): string => (e.whole ? "Whole video" : groupName(e.group));

// The few are in sight, all the others answer to their name when it is typed.
export function addEffect(p: ShellProps, t: number, rect?: Rect4): MenuRow {
  const row = (thing: Thing, more: string): MenuRow => ({
    label: thing.name,
    icon: <Glyph of={thing.mark} size={17} />,
    more,
    run: () => void p.edits.add(thing, t).then((ids) => ids.length && wantsWords(thing) && p.focusWords()),
  });
  const look = (e: LookEntry) => row(lookThing(e, e.needs.includes("rect") ? rect : undefined), where(e));
  const few = rect ? FEW_AT : FEW;
  return {
    label: "Add an effect",
    icon: <Glyph of="effects" size={17} />,
    sub: [
      ...(rect ? [] : [row(thingOf("text"), "Words")]),
      ...few.map((key) => look(entryOf(key)!)),
      "-",
      {
        label: "All effects…",
        icon: icon(IconLayoutGrid),
        run: () => {
          p.onSeek(t);
          p.picks.openSection("effects");
        },
      },
    ],
    rest: [
      ...READY_THINGS.map((t) => row(t, t.hint)),
      ...LOOKS.filter((e) => !few.includes(e.key) && e.key !== FREE_TEXT && e.group !== "own").map(look),
      ...[...TEXT_THINGS, ...MIX_THINGS].map((t) => row(t, t.hint)),
    ],
  };
}
