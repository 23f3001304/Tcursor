import type { RecentProject } from "../../shared/ipc";

const OWN_NAME = /^(rec|film)-(\d{13})$/;

export const takenAt = (t: RecentProject): number => Number(OWN_NAME.exec(t.name)?.[2] ?? t.opened_unix_ms);

export function friendlyDate(ms: number, now = Date.now(), locale?: string): string {
  const [then, today] = [new Date(ms), new Date(now)];
  const time = then.toLocaleTimeString(locale, { hour: "numeric", minute: "2-digit" });
  const day = (d: Date) => new Date(d.getFullYear(), d.getMonth(), d.getDate()).getTime();
  const ago = Math.round((day(today) - day(then)) / 86_400_000);
  if (ago === 0) return `Today, ${time}`;
  if (ago === 1) return `Yesterday, ${time}`;
  const year = then.getFullYear() === today.getFullYear() ? undefined : "numeric";
  const date = then.toLocaleDateString(locale, {
    weekday: year ? undefined : "short",
    day: "numeric",
    month: "short",
    year,
  });
  return year ? date : `${date}, ${time}`;
}

export function lengthOf(ms: number | null | undefined): string {
  if (!ms) return "";
  const s = Math.round(ms / 1000);
  const [h, m, rest] = [Math.floor(s / 3600), Math.floor((s % 3600) / 60), String(s % 60).padStart(2, "0")];
  return h ? `${h}:${String(m).padStart(2, "0")}:${rest}` : `${m}:${rest}`;
}

export function wordsOf(t: RecentProject, now?: number, locale?: string): { title: string; note: string } {
  const date = friendlyDate(takenAt(t), now, locale);
  const length = lengthOf(t.duration_ms);
  const own = OWN_NAME.exec(t.name)?.[1];
  if (own === "rec") return { title: date, note: length };
  if (own) return { title: "Film", note: date };
  return { title: t.name, note: [date, length].filter(Boolean).join(" · ") };
}
