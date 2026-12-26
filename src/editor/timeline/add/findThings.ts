import type { Thing } from "../model/things";

export function findThings(all: readonly Thing[], query: string): Thing[] {
  const words = query.toLowerCase().split(/\s+/).filter(Boolean);
  return all.filter((t) => {
    const text = `${t.name} ${t.hint} ${t.words}`.toLowerCase();
    return words.every((w) => text.includes(w));
  });
}
