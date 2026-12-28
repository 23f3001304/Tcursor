import type { DirectorPlan, PlanStep, StepBlock, StepBlockKind } from "../../../shared/ipc/director";
import type { Mark } from "../../shell/glyphs/Glyph";
import { hintId, type BlockKind } from "../../timeline/model/blocks";
import { clock } from "../../util/clock";
import { hintBlock, type PlanRow } from "./rows";

const LOOKS: Record<StepBlockKind, { mark: Mark; block: BlockKind }> = {
  zoom: { mark: "zoom", block: "zoom" },
  cut: { mark: "cut", block: "cut" },
  speed: { mark: "speed", block: "speed" },
  clip: { mark: "recording", block: "clip" },
  layout: { mark: "layout", block: "layout" },
  text: { mark: "text", block: "text" },
  caption: { mark: "captions", block: "caption" },
  look: { mark: "effects", block: "fx" },
  mark: { mark: "highlight", block: "fx" },
  camera: { mark: "camera", block: "cam" },
  sound: { mark: "sound", block: "sound" },
  voice: { mark: "voice", block: "voice" },
  music: { mark: "music", block: "music" },
};
const RARE: StepBlockKind[] = [
  "look",
  "text",
  "mark",
  "layout",
  "camera",
  "caption",
  "zoom",
  "voice",
  "music",
  "sound",
  "speed",
  "cut",
];

// Music for the whole video comes without an end.
const endOf = (b: StepBlock) => (b.kind === "music" && !b.to ? Infinity : b.to);

const hint = (b: StepBlock) => ({
  ...hintBlock(LOOKS[b.kind].block, hintId(b.id), { s: b.from, e: endOf(b) }, b.name),
  row: b.layer,
});

function markOf({ blocks }: PlanStep): Mark {
  const kind = RARE.find((k) => blocks.some((b) => b.kind === k)) ?? blocks[0]?.kind;
  return kind ? LOOKS[kind].mark : "cut";
}

export const rowsOfPlan = (plan: DirectorPlan): PlanRow[] =>
  plan.steps.map((s) => ({
    id: s.id,
    name: s.why,
    more: s.blocks.length ? `${s.what}, at ${clock(s.at_ms, 0)}` : s.what,
    mark: markOf(s),
    ops: [],
    blocks: s.blocks.map(hint),
    at: s.at_ms,
    rect: null,
  }));
