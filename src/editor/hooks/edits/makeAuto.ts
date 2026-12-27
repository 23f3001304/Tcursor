import type { Zoom } from "../../../shared/edit";
import { lengthOf } from "../../timeline/model/quiet";
import type { Span } from "../../timeline/model/blocks";
import type { Edits } from "./makeEdits";

export interface AutoIo {
  edits: Edits;
  clicks: () => Promise<Zoom[]>;
  zooms: () => readonly Zoom[];
  quiet: () => readonly Span[];
  say: (text: string) => void;
}

const count = (n: number, word: string) => `${n} ${word}${n === 1 ? "" : "s"}`;

export const apart = (found: readonly Zoom[], have: readonly Zoom[]): Zoom[] =>
  found.filter((z) => !have.some((h) => z.start_ms < h.end_ms && z.end_ms > h.start_ms));

const SAY_AFTER_MS = 500;

export function makeAuto(io: AutoIo) {
  let looking = false;
  return {
    zoomClicks: async (): Promise<number> => {
      if (looking) return 0;
      looking = true;
      const wait = setTimeout(() => io.say("Looking at what you clicked"), SAY_AFTER_MS);
      const found = await io.clicks().catch(() => null);
      clearTimeout(wait);
      looking = false;
      if (!found) {
        io.say("Your clicks could not be read from this recording");
        return 0;
      }
      const zooms = apart(found, io.zooms());
      if (!zooms.length) {
        io.say(found.length ? "Every click already has a zoom" : "There are no clicks to zoom in on");
        return 0;
      }
      const ids = await io.edits.addRun({ op: "add_zooms", zooms });
      if (ids.length) io.say(`Added ${count(ids.length, "zoom")}`);
      return ids.length;
    },
    cutQuiet: async (): Promise<number> => {
      const quiet = io.quiet();
      if (!quiet.length) {
        io.say("There are no quiet parts to cut");
        return 0;
      }
      const spans = quiet.map((q): [number, number] => [q.s, q.e]);
      if (!(await io.edits.run({ op: "add_cuts", spans }))) return 0;
      io.say(`Cut ${count(quiet.length, "quiet part")}, ${(lengthOf(quiet) / 1000).toFixed(1)} s shorter`);
      return quiet.length;
    },
  };
}

export type Auto = ReturnType<typeof makeAuto>;
