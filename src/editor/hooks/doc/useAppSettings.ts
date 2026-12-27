import { useEffect, useRef, useState } from "react";
import { getSettings, setSettings } from "../../../shared/ipc";
import type { Settings } from "../../../hud/settings/settings";

// Two pages can show the same settings at once, so each hears what the other wrote.
const heard = new Set<(s: Settings) => void>();

export function useAppSettings() {
  const [app, setApp] = useState<Settings | null>(null);
  const live = useRef(true);
  const last = useRef<Promise<void>>(Promise.resolve());
  useEffect(() => {
    live.current = true;
    heard.add(setApp);
    getSettings()
      .then((s) => live.current && setApp(s))
      .catch(() => {});
    return () => {
      live.current = false;
      heard.delete(setApp);
    };
  }, []);
  // Reads them again first: another window may have changed something else since.
  const write = (change: (s: Settings) => Settings) => {
    const run = async () => {
      const next = change(await getSettings());
      await setSettings(next);
      heard.forEach((hear) => hear(next));
    };
    last.current = last.current.then(run).catch(() => {});
  };
  return { app, write };
}
