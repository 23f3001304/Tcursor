import { useCallback, useEffect, useState } from "react";
import { GROUPS, type LookGroup } from "../../../shared/looks/catalog";
import { READY_GROUPS } from "../../../shared/made/recipes";
import type { Thing } from "../../timeline/model/things";

export type EffectTab = "studio" | "yours" | "basics" | Exclude<LookGroup, "own"> | "mixes";

export const TABS: { value: EffectTab; label: string }[] = [
  { value: "studio", label: "Studio" },
  { value: "yours", label: "Yours" },
  { value: "basics", label: "Basics" },
  ...GROUPS.flatMap((g) => (g.key === "own" ? [] : { value: g.key, label: g.name })),
  { value: "mixes", label: "Mixes" },
];

const OLDER_WORDS = "More word effects";
// Two pages are long, so what they show stands under small headings, by kind.
export function sectionsOf(tab: EffectTab, things: readonly Thing[]): { name: string; things: Thing[] }[] {
  if (tab === "studio")
    return READY_GROUPS.map(({ name }) => ({ name, things: things.filter((t) => t.hint === name) }));
  if (tab !== "words") return [{ name: tabName(tab), things: [...things] }];
  const names = [...new Set(things.filter((t) => t.like).map((t) => t.hint))];
  const ready = names.map((name) => ({ name, things: things.filter((t) => t.like && t.hint === name) }));
  return [...ready, { name: OLDER_WORDS, things: things.filter((t) => !t.like) }];
}

const KEY = "tcursor.editor.effects";
const EVENT = "tcursor:effects-tab";
const FIRST: EffectTab = "studio";
const isTab = (v: unknown): v is EffectTab => TABS.some((t) => t.value === v);

export function readTab(): EffectTab {
  try {
    const kept = localStorage.getItem(KEY);
    return isTab(kept) ? kept : FIRST;
  } catch {
    return FIRST;
  }
}

export function openTab(tab: EffectTab): void {
  try {
    localStorage.setItem(KEY, tab);
  } catch {}
  window.dispatchEvent(new CustomEvent(EVENT, { detail: tab }));
}

export function useTab(): [EffectTab, (tab: EffectTab) => void] {
  const [tab, setTab] = useState(readTab);
  useEffect(() => {
    const onOpen = (e: Event) => setTab((e as CustomEvent<EffectTab>).detail);
    window.addEventListener(EVENT, onOpen);
    return () => window.removeEventListener(EVENT, onOpen);
  }, []);
  return [tab, useCallback(openTab, [])];
}

export function tabOf(t: Thing): EffectTab {
  if (t.id === "mix") return "mixes";
  if (t.made) return t.made.kept ? "yours" : "studio";
  if (t.kind === "fx") return "point-out";
  return t.id === "look" ? (t.mark as EffectTab) : "basics";
}

export const tabName = (tab: EffectTab): string => TABS.find((t) => t.value === tab)!.label;

export const SPOTLIGHT = "Spotlight all the time";
export const tabForSetting = (name: string): EffectTab => (name === SPOTLIGHT ? "point-out" : "basics");
