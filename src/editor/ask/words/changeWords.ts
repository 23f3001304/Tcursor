import type { EditDoc, EditOp } from "../../../shared/edit";
import { hasSize } from "../../model/graphic";
import { pickedOf, selectedClip, wordFor, type SelectedClip } from "../../model/selected";
import { hides } from "../../model/strength";
import { movementPatch, type Pace } from "../../inspectors/zoom/movement";
import { mainValue, RATES, ZOOM_RANGE } from "../../timeline/quick/mainValue";
import { oneOp, opsForChanges, removeOps, type Change } from "../../timeline/model/blockOps";
import { blocksOf, type Block } from "../../timeline/model/blocks";
import { overlaps } from "../../timeline/model/rows";
import { freeRow, MIN_LEN, neighbours, room } from "../../timeline/model/place";
import { sayIn } from "./lookWords";

export interface WordChange {
  op: EditOp;
  did: string;
}

type Verb = "more" | "less" | Pace | "longer" | "shorter" | "remove" | "cursor" | "whole";

const SAID: Record<Verb, string> = {
  more: "more closer bigger larger stronger darker tighter nearer",
  less: "less wider smaller weaker lighter further farther back",
  calm: "slower slow slowly calm calmer gentle gentler soft softer",
  smooth: "smooth smoother",
  snappy: "faster fast quick quicker snappy snappier",
  longer: "longer",
  shorter: "shorter",
  remove: "delete remove",
  cursor: "follow cursor mouse",
  whole: "whole entire",
};
const VERBS = new Map(
  Object.entries(SAID).flatMap(([verb, said]) => said.split(" ").map((w) => [w, verb as Verb] as const)),
);
const ALL = new Set(["all", "every", "each"]);
const SMALL_WORDS = new Set(
  "a an and at bit for go in is it keep little make me move much of on out please set slightly the them these this to up video with zoom zooms blur blurs caption captions title titles text texts effect effects highlight highlights spotlight spotlights speed layout layouts cut cuts".split(
    " ",
  ),
);
const LONGER_MS = 1000;
const SPOKEN =
  /^(?:(?:make|change|have)\s+(?:it|this|the words?|the text)\s+)?(?:say|says|to|rewrite (?:it )?(?:as|to))[:\s]+["“']?(.+?)["”']?$/i;
const TIMES = /^(\d+(?:\.\d+)?)(?:x|×)?$/;

const MORE_LESS: Partial<Record<SelectedClip["kind"], [string, string]>> = {
  zoom: ["closer", "wider"],
  speed: ["faster", "slower"],
  text: ["bigger", "smaller"],
  look: ["stronger", "lighter"],
};

interface Said {
  verbs: Set<Verb>;
  all: boolean;
  times: number | null;
}

export function readWords(query: string): Said | null {
  const said: Said = { verbs: new Set(), all: false, times: null };
  for (const w of query
    .toLowerCase()
    .replace(/[.,!?]+(?=\s|$)/g, "")
    .split(/\s+/)
    .filter(Boolean)) {
    const verb = VERBS.get(w);
    const n = TIMES.exec(w);
    if (verb) said.verbs.add(verb);
    else if (ALL.has(w)) said.all = true;
    else if (n) said.times = +n[1];
    else if (w !== "times" && !SMALL_WORDS.has(w)) return null;
  }
  return said.verbs.size || said.times !== null ? said : null;
}

function alike(doc: EditDoc, first: SelectedClip): string[] {
  return [doc.zooms, doc.effects, doc.looks ?? [], doc.layout, doc.cuts, doc.speed, doc.captions, doc.texts]
    .flat()
    .map((x) => x.id)
    .filter((id) => {
      const hit = selectedClip(doc, id);
      return hit?.kind === first.kind && wordFor(hit) === wordFor(first);
    });
}

function resized(blocks: readonly Block[], ids: ReadonlySet<string>, by: number, dur: number): Change[] {
  return blocks
    .filter((b) => ids.has(b.id) && b.kind !== "cam" && b.kind !== "clip")
    .map((from) => {
      const free = room(from, neighbours(from, blocks), dur);
      return { from, to: { ...from, e: Math.max(from.s + MIN_LEN, Math.min(free.e, from.e + by)) } };
    });
}

function stretched(blocks: readonly Block[], ids: ReadonlySet<string>, dur: number): Change[] {
  const taken = blocks.filter((b) => b.track === "effect" && !ids.has(b.id));
  return blocks
    .filter((b) => ids.has(b.id) && b.track === "effect")
    .map((from) => {
      const span = { s: 0, e: dur };
      const mine = taken.filter((o) => o.row === from.row);
      const to = { ...from, ...span, row: overlaps(span, mine) ? freeRow(span, taken) : from.row };
      taken.push(to);
      return { from, to };
    });
}

export function changeWords(
  query: string,
  doc: EditDoc,
  picks: readonly string[],
  q: { dur: number; dim: number },
): WordChange | null {
  const picked = pickedOf(doc, picks);
  if (!picked?.same) return null;
  const { first } = picked;
  const text = SPOKEN.exec(query.trim())?.[1];
  if (text && picked.hits.length === 1 && !readWords(query)) {
    if (first.kind === "text")
      return { op: { op: "update_text", id: first.text.id, text }, did: "Words changed" };
    const says = first.kind === "look" && sayIn(first.look, text);
    if (first.kind === "look" && says)
      return { op: { op: "update_look", id: first.look.id, ...says }, did: "Words changed" };
    if (first.kind === "caption")
      return { op: { op: "update_caption", id: first.caption.id, text }, did: "Words changed" };
  }
  const said = readWords(query);
  if (!said) return null;
  const ids = new Set(said.all ? alike(doc, first) : picks);
  const to = pickedOf(doc, [...ids])!;
  const blocks = blocksOf(doc, q.dur);
  const ops: EditOp[] = [];
  const did: string[] = [];
  const put = (word: string, made: readonly EditOp[]) => {
    ops.push(...made);
    if (made.length) did.push(word);
  };

  for (const verb of said.verbs) {
    if (verb === "remove") {
      const op = said.verbs.size === 1 && said.times === null ? removeOps(doc, [...ids]) : null;
      return op && { op, did: `${to.label} removed` };
    }
    if (verb === "longer" || verb === "shorter")
      put(
        verb,
        opsForChanges(resized(blocks, ids, verb === "longer" ? LONGER_MS : -LONGER_MS, q.dur), blocks, q.dur),
      );
    else if (verb === "whole" && first.kind === "look")
      put(
        "as long as the video",
        [...ids].map((id) => ({ op: "update_look" as const, id, whole: true })),
      );
    else if (verb === "whole")
      put("as long as the video", opsForChanges(stretched(blocks, ids, q.dur), blocks, q.dur));
    else if (first.kind === "zoom" && (verb === "calm" || verb === "smooth" || verb === "snappy"))
      put(
        verb === "calm" ? "calmer" : verb === "snappy" ? "snappier" : "smooth",
        [...ids].map((id) => ({
          op: "update_zoom" as const,
          id,
          ...movementPatch(verb),
        })),
      );
    else if (first.kind === "zoom" && verb === "cursor")
      put(
        "follow the cursor",
        [...ids].map((id) => ({ op: "update_zoom" as const, id, target: "cursor" as const })),
      );
    else {
      const up = verb === "more" || (first.kind === "speed" && verb === "snappy");
      const down = verb === "less" || (first.kind === "speed" && verb === "calm");
      const value = up || down ? mainValue(to.hits, q.dim) : null;
      const masks =
        first.kind === "mask" && hides(first.effect.kind) ? ["stronger", "lighter"] : ["darker", "lighter"];
      if (!value) return null;
      const said = first.kind === "look" && hasSize(first.look) ? "text" : first.kind;
      put((MORE_LESS[said] ?? masks)[up ? 0 : 1], up ? value.more : value.less);
    }
  }
  if (said.times !== null) {
    const { times } = said;
    if (first.kind === "zoom") {
      const scale = Math.max(ZOOM_RANGE[0], Math.min(ZOOM_RANGE[1], times));
      put(
        `${scale}×`,
        [...ids].map((id) => ({ op: "update_zoom" as const, id, scale })),
      );
    } else if (first.kind === "speed") {
      const factor = [...RATES].sort((a, b) => Math.abs(a - times) - Math.abs(b - times))[0];
      put(
        `${factor}×`,
        [...ids].map((id) => ({ op: "update_speed" as const, id, factor })),
      );
    } else return null;
  }
  const op = oneOp(ops);
  const now = ids.size > 1 ? "now follow" : "now follows";
  return op && { op, did: `${to.label} made ${did.join(", ")}`.replace("made follow", now) };
}
