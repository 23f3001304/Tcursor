import type { Dispatch, RefObject, SetStateAction } from "react";
import type { Editing } from "../edits/useEditing";
import { openAddFrom } from "../../timeline/bar/openAdd";
import { openPickedMenu } from "../../timeline/menus/openPickedMenu";
import { zoomLine } from "../../timeline/bar/ZoomControl";
import { thingOf, type ThingId } from "../../timeline/model/things";
import type { Picks } from "./usePicks";
import type { KeyJobs } from "./useEditorKeymap";

const STEP_MS = 1000 / 30;
const BIG_STEP_MS = 1000;

export function keyJobs(a: {
  editing: Editing;
  picks: Picks;
  dur: number;
  timeRef: RefObject<number>;
  onSeek: (ms: number) => void;
  onPlayToggle: () => void;
  onOverlay: () => void;
  setAimOn: Dispatch<SetStateAction<boolean>>;
  escOwned: boolean;
}): KeyJobs {
  const { editing, picks, dur, timeRef, onSeek } = a;
  const { edits, line, lineUi, plan, focusWords } = editing;
  const step = (by: number) => {
    const to = Math.max(0, Math.min(dur, timeRef.current + by));
    onSeek(to);
    line.current?.show({ s: to, e: to });
  };
  const add = (id: ThingId) =>
    void edits.add(thingOf(id)).then((ids) => ids.length && id === "title" && focusWords());
  return {
    play: a.onPlayToggle,
    back: (big) => step(big ? -BIG_STEP_MS : -STEP_MS),
    forward: (big) => step(big ? BIG_STEP_MS : STEP_MS),
    add: () => openAddFrom(lineUi),
    zoom: () => add("zoom"),
    text: () => add("title"),
    ask: () => document.getElementById("e-ask")?.focus(),
    split: () => void edits.split(),
    duplicate: () => void edits.duplicate(),
    all: edits.selectAll,
    delete: () => void edits.remove(),
    menu: () => openPickedMenu(line.current),
    deselect: () => {
      if (line.current?.pointer.cancel() || a.escOwned) return;
      if (plan.rows) return plan.drop();
      a.setAimOn(false);
      picks.pick([]);
    },
    closer: () => zoomLine(line.current, 1.6),
    wider: () => zoomLine(line.current, 1 / 1.6),
    whole: () => {
      line.current?.view.zoomToShare(0, 0);
      line.current?.wake();
    },
    overlay: a.onOverlay,
  };
}
