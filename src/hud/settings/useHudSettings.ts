import { useCallback, useEffect, useState } from "react";
import { getSettings, setSettings } from "../../shared/ipc";
import { applyTheme } from "../preferences/applyTheme";
import type { InterfaceSettings, Settings } from "./settings";

const show = (ui: InterfaceSettings) => applyTheme(ui.theme, ui.accent);

export function useHudSettings() {
  const [settings, setLocal] = useState<Settings | null>(null);
  const ui = settings?.ui;

  const reload = useCallback(() => {
    getSettings()
      .then(setLocal)
      .catch(() => {});
  }, []);
  useEffect(reload, [reload]);

  useEffect(() => {
    if (!ui) return;
    show(ui);
    const system = matchMedia("(prefers-color-scheme: dark)");
    const change = () => show(ui);
    system.addEventListener("change", change);
    return () => system.removeEventListener("change", change);
  }, [ui]);

  const save = useCallback((next: Settings) => {
    setLocal(next);
    setSettings(next).catch(() => {});
  }, []);

  return { settings, save, reload };
}
