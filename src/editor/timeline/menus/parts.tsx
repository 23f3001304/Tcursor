import type { IconCheck } from "@tabler/icons-react";
import { IconSelectAll, IconTrash } from "@tabler/icons-react";
import type { MenuItem } from "../../menu/types";
import type { ShellProps } from "../../shell/shellProps";
import type { TrackId } from "../model/blocks";

export const icon = (I: typeof IconCheck) => <I size={17} stroke={1.7} />;

export type Choice<T> = readonly [label: string, value: T, more?: string];

export const choices = <T,>(all: readonly Choice<T>[], now: T | undefined, set: (v: T) => void): MenuItem[] =>
  all.map(([label, v, more]) => ({ label, more, on: v === now, run: () => set(v) }));

export const nearest = <T extends number>(
  all: readonly Choice<T>[],
  now: number,
  within = 0.02,
): T | undefined => all.find(([, v]) => Math.abs(v - now) <= within)?.[1];

export function allOf(p: ShellProps, track: TrackId): MenuItem[] {
  const ids = p.edits
    .blocks()
    .filter((b) => b.track === track && b.id)
    .map((b) => b.id);
  if (!ids.length) return [];
  return [
    "-",
    {
      label: ids.length > 1 ? `Select all ${ids.length}` : "Select it",
      icon: icon(IconSelectAll),
      run: () => p.picks.pick(ids, "line"),
    },
    { label: "Clear this track", icon: icon(IconTrash), bad: true, run: () => void p.edits.remove(ids) },
  ];
}
