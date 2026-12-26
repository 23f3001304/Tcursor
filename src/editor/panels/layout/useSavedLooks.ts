import { useEffect, useRef, useState } from "react";
import { getSettings, setSettings } from "../../../shared/ipc";
import type { Settings } from "../../../hud/settings/settings";

export function useSavedLooks() {
  const [app, setApp] = useState<Settings | null>(null);
  const live = useRef(true);
  const last = useRef<Promise<void>>(Promise.resolve());
  useEffect(() => {
    live.current = true;
    getSettings()
      .then((s) => live.current && setApp(s))
      .catch(() => {});
    return () => {
      live.current = false;
    };
  }, []);
  const write = (change: (s: Settings) => Settings) => {
    const run = async () => {
      const next = change(await getSettings());
      await setSettings(next);
      if (live.current) setApp(next);
    };
    last.current = last.current.then(run).catch(() => {});
  };
  return { looks: app?.layout_presets ?? [], start: app?.appearance ?? null, write };
}
