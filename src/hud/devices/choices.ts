import { useCallback, useState } from "react";

export interface Choices {
  screen: string | null;
  mic: string | null;
  cam: string | null;
  camOn: boolean;
  micOn: boolean;
  sysOn: boolean;
  compat: boolean;
}

const KEY = "tcursor.hud.choices";

export const FIRST: Choices = {
  screen: null,
  mic: null,
  cam: null,
  camOn: true,
  micOn: true,
  sysOn: false,
  compat: false,
};

export function readChoices(): Choices {
  try {
    const kept = JSON.parse(localStorage.getItem(KEY) ?? "{}") as Record<string, unknown>;
    const out: Record<string, unknown> = { ...FIRST };
    for (const [k, first] of Object.entries(FIRST)) {
      const v = kept[k];
      if (typeof v === (first === null ? "string" : "boolean")) out[k] = v;
    }
    return out as unknown as Choices;
  } catch {
    return FIRST;
  }
}

function keep(c: Choices): void {
  const screen = c.screen?.startsWith("window:") ? null : c.screen;
  try {
    localStorage.setItem(KEY, JSON.stringify({ ...c, screen }));
  } catch {}
}

export function useChoices() {
  const [choices, setChoices] = useState(readChoices);
  const choose = useCallback((patch: Partial<Choices>) => {
    setChoices((was) => {
      const next = { ...was, ...patch };
      keep(next);
      return next;
    });
  }, []);
  return [choices, choose] as const;
}
