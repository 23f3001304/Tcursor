import { useSyncExternalStore } from "react";
import { DARK, LIGHT, type Tones } from "./paint/tones";

const LIGHT_QUERY = "(prefers-color-scheme: light)";

function watch(fn: () => void): () => void {
  const seen = new MutationObserver(fn);
  seen.observe(document.documentElement, { attributes: true, attributeFilter: ["data-theme"] });
  const media = matchMedia(LIGHT_QUERY);
  media.addEventListener("change", fn);
  return () => {
    seen.disconnect();
    media.removeEventListener("change", fn);
  };
}

export function tonesFor(theme: string | undefined, systemIsLight: boolean): Tones {
  return theme === "light" || (theme === "system" && systemIsLight) ? LIGHT : DARK;
}

const now = () => tonesFor(document.documentElement.dataset.theme, matchMedia(LIGHT_QUERY).matches);

export const useTones = (): Tones => useSyncExternalStore(watch, now, () => DARK);
