import type { ReactNode } from "react";

export interface MenuRow {
  label: string;
  icon?: ReactNode;
  keys?: string;
  more?: string;
  on?: boolean;
  bad?: boolean;
  off?: boolean;
  picture?: string;
  sub?: MenuItem[];
  rest?: MenuRow[];
  run?: () => void;
}

export type MenuItem = "-" | MenuRow;

export interface MenuSpec {
  title: string;
  hint: string;
  items: MenuItem[];
  ask?: (text: string) => void;
}

export interface MenuPoint {
  x: number;
  y: number;
}

export const isRow = (i: MenuItem | undefined): i is MenuRow => i !== undefined && i !== "-";

export function tidy(items: (MenuItem | false | null | undefined)[]): MenuItem[] {
  const out: MenuItem[] = [];
  for (const i of items) {
    if (!i) continue;
    if (i === "-" && (!out.length || out[out.length - 1] === "-")) continue;
    out.push(i);
  }
  while (out[out.length - 1] === "-") out.pop();
  return out;
}

export function searchMenu(items: MenuItem[], query: string): MenuRow[] {
  const words = query.toLowerCase().split(/\s+/).filter(Boolean);
  const hit = (text: string) => words.every((w) => text.toLowerCase().includes(w));
  return items.filter(isRow).flatMap((i) => {
    if (!i.sub) return hit(i.label) ? [i] : [];
    return [...i.sub.filter(isRow), ...(i.rest ?? [])]
      .filter((s) => hit(`${i.label} ${s.label} ${s.more ?? ""}`))
      .map((s) => ({
        ...s,
        label: `${i.label}: ${s.label.toLowerCase()}`,
        icon: i.icon,
        picture: undefined,
      }));
  });
}

export function stepRow(items: MenuItem[], from: number, by: 1 | -1): number {
  const usable = (i: MenuItem) => isRow(i) && !i.off;
  if (!items.some(usable)) return -1;
  let k = from;
  do k = (k + by + items.length) % items.length;
  while (!usable(items[k]));
  return k;
}
