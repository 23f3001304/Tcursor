import { IconLayoutGrid } from "@tabler/icons-react";
import type { MenuRow } from "../../../menu/types";
import { beginAt } from "../../../panels/effects/shelves/useShelves";
import { Glyph } from "../../../shell/glyphs/Glyph";
import type { ShellProps } from "../../../shell/shellProps";
import { MUSIC_THINGS, SOUND_THINGS } from "../../model/soundThings";
import type { Thing } from "../../model/things";
import { icon } from "../parts";

const FEW = ["whoosh", "click", "pop", "low-hit", "riser", "ping"];

// The few are in sight, all the others answer to their name.
export function addSound(p: ShellProps, t: number): MenuRow {
  const row = (thing: Thing): MenuRow => ({
    label: thing.name,
    icon: <Glyph of={thing.mark} size={17} />,
    more: thing.hint,
    run: () => void p.edits.add(thing, Math.max(0, t - thing.sound!.hit)),
  });
  const few = FEW.map((key) => SOUND_THINGS.find((s) => s.sound!.kind === key)!);
  return {
    label: "Add a sound",
    icon: <Glyph of="sound" size={17} />,
    sub: [
      ...few.map(row),
      "-",
      {
        label: "All sounds and music…",
        icon: icon(IconLayoutGrid),
        run: () => {
          p.onSeek(t);
          p.picks.openSection("sound");
        },
      },
    ],
    rest: [...SOUND_THINGS.filter((s) => !few.includes(s)), ...MUSIC_THINGS].map(row),
  };
}

export const sayHere = (p: ShellProps, t: number): MenuRow => ({
  label: "Say something",
  icon: <Glyph of="voice" size={17} />,
  run: () => {
    p.onSeek(t);
    beginAt("say");
    p.picks.openSection("sound");
  },
});
