import { GROUPS, type LookGroup } from "../../../../shared/looks/catalog";
import { READY_GROUPS } from "../../../../shared/made/recipes";
import type { Thing } from "../../../timeline/model/things";

export type ShelfKey = "basics" | "studio" | "colour" | "mixes" | "yours" | Exclude<LookGroup, "own">;

const COLOUR = { value: "colour", label: "Colour" } as const;
const groups = GROUPS.flatMap((g) => (g.key === "own" ? [] : { value: g.key, label: g.name }));
const afterLight = groups.findIndex((g) => g.value === "light") + 1;

// All of them stand under each other on one page, in this order.
export const SHELVES: readonly { value: ShelfKey; label: string }[] = [
  { value: "basics", label: "Basics" },
  { value: "studio", label: "Studio" },
  ...groups.slice(0, afterLight),
  COLOUR,
  ...groups.slice(afterLight),
  { value: "mixes", label: "Mixes" },
  { value: "yours", label: "Yours" },
];

export const shelfName = (key: ShelfKey): string => SHELVES.find((s) => s.value === key)!.label;

const OLDER_WORDS = "More word effects";
// Two of them are long, so what they hold stands under small headings, by kind.
export function partsOf(key: ShelfKey, things: readonly Thing[]): { name: string; things: Thing[] }[] {
  if (key === "studio")
    return READY_GROUPS.map(({ name }) => ({ name, things: things.filter((t) => t.hint === name) }));
  if (key !== "words") return [{ name: shelfName(key), things: [...things] }];
  const names = [...new Set(things.filter((t) => t.like).map((t) => t.hint))];
  const ready = names.map((name) => ({ name, things: things.filter((t) => t.like && t.hint === name) }));
  return [...ready, { name: OLDER_WORDS, things: things.filter((t) => !t.like) }];
}

export function shelfOf(t: Thing): ShelfKey {
  if (t.id === "mix") return "mixes";
  if (t.made) return t.made.kept ? "yours" : "studio";
  if (t.kind === "fx") return "point-out";
  return t.id === "look" ? (t.mark as ShelfKey) : "basics";
}
