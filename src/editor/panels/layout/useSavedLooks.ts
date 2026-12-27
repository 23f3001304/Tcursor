import { useAppSettings } from "../../hooks/doc/useAppSettings";

export function useSavedLooks() {
  const { app, write } = useAppSettings();
  return { looks: app?.layout_presets ?? [], start: app?.appearance ?? null, write };
}
