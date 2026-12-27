import { graphicOf, STYLES } from "./ready";
import type { Art, Row } from "./types";

type Written = Row | string | [string, ...number[]];

const whole = (r: Written): Row => {
  if (typeof r === "string") return { name: r, value: 0 };
  if (!Array.isArray(r)) return { ...r, value: r.value ?? 0 };
  const [name, value = 0, ...more] = r;
  return { name, value, ...(more.length && { more }) };
};

// A ready-made graphic as the engine keeps it in a video: its rows are written out, and it names its style.
export function stored(key: string, over: Partial<Art> = {}): Art {
  const { name, art } = structuredClone(graphicOf(key)!);
  const tables = Object.entries((art.data ?? {}) as Record<string, Written[]>);
  return {
    say: name,
    size: [1600, 900],
    style: STYLES[0].key,
    parts: [],
    ...art,
    like: key,
    data: Object.fromEntries(tables.map(([k, rows]) => [k, rows.map(whole)])),
    ...over,
  };
}
