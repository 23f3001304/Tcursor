export function clock(ms: number, digits: 0 | 1 | 2 = 1): string {
  const unit = 10 ** digits;
  const total = Math.round((Math.max(0, ms) / 1000) * unit) / unit;
  const min = Math.floor(total / 60);
  const sec = (total - min * 60).toFixed(digits);
  return `${min}:${sec.padStart(digits ? digits + 3 : 2, "0")}`;
}

export function parseClock(text: string): number | null {
  const t = text
    .trim()
    .replace(/s(ec)?$/i, "")
    .trim();
  const m = /^(?:(\d+):)?(\d+(?:\.\d+)?|\.\d+)$/.exec(t);
  if (!m) return null;
  return Math.round((Number(m[1] ?? 0) * 60 + Number(m[2])) * 1000);
}

export const seconds = (ms: number, digits = 1): string => `${(ms / 1000).toFixed(digits)} s`;
