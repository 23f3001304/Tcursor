import { useEffect, useState } from "react";
import { graphicIcons, type Sign } from "../../../../shared/ipc/graphics";

const known = new Map<string, Sign | null>();

const keep = (all: readonly Sign[]) => all.forEach((s) => known.set(s.name, s));

export async function findSigns(words: string): Promise<Sign[]> {
  const got = (await graphicIcons(words).catch(() => null)) ?? [];
  keep(got);
  return got;
}

// The outlines of one icon by its name, asked for once.
export function useSign(name: string): Sign | null {
  const [, again] = useState(0);
  useEffect(() => {
    if (!name || known.has(name)) return;
    let live = true;
    void findSigns(name).then(() => {
      if (!known.has(name)) known.set(name, null);
      if (live) again((n) => n + 1);
    });
    return () => {
      live = false;
    };
  }, [name]);
  return known.get(name) ?? null;
}
