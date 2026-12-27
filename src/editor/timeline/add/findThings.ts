import type { Thing } from "../model/things";

export function findThings(all: readonly Thing[], query: string): Thing[] {
  const said = query.trim().toLowerCase();
  const words = said.split(/\s+/).filter(Boolean);
  if (!words.length) return [...all];
  const rank = (t: Thing): number => {
    const name = t.name.toLowerCase();
    if (name.startsWith(said)) return 0;
    if (words.every((w) => name.includes(w))) return 1;
    const text = ` ${name} ${t.hint} ${t.words}`.toLowerCase();
    return words.every((w) => name.includes(w) || text.includes(` ${w}`)) ? 2 : 3;
  };
  const ranked = all.map((t) => ({ t, at: rank(t) })).filter((r) => r.at < 3);
  return ranked.sort((a, b) => a.at - b.at).map((r) => r.t);
}
