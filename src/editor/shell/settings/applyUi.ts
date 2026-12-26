import type { InterfaceSettings, Settings, ZoomSettings } from "../../../hud/settings/settings";
import { applyTheme } from "../../../hud/preferences/applyTheme";
import { getSettings, setSettings } from "../../../shared/ipc";

export function applyProjectUi(ui: InterfaceSettings): void {
  applyTheme(ui.theme, ui.accent);
}

export interface AppSettingsIo {
  getSettings: () => Promise<Settings>;
  setSettings: (s: Settings) => Promise<void>;
}

export interface AppPatch {
  ui?: Partial<InterfaceSettings>;
  zoom?: Partial<ZoomSettings>;
}

export function mirrorToApp(
  patch: AppPatch,
  io: AppSettingsIo = { getSettings, setSettings },
): Promise<void> {
  return io
    .getSettings()
    .then((s) => io.setSettings({ ...s, ui: { ...s.ui, ...patch.ui }, zoom: { ...s.zoom, ...patch.zoom } }))
    .catch(() => {});
}
