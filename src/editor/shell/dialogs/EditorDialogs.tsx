import type { EditDoc } from "../../../shared/edit";
import { ShortcutsOverlay } from "./ShortcutsOverlay";
import { EditorSettingsDialog } from "../settings/EditorSettingsDialog";

export function EditorDialogs({
  settings,
  showShortcuts,
  onCloseShortcuts,
  settingsAt,
  onCloseSettings,
  onSaveSettings,
  onApplyMotion,
}: {
  settings: EditDoc["settings"];
  showShortcuts: boolean;
  onCloseShortcuts: () => void;
  settingsAt: "" | "all" | "ai";
  onCloseSettings: () => void;
  onSaveSettings: (s: EditDoc["settings"]) => void;
  onApplyMotion: () => void;
}) {
  return (
    <>
      <ShortcutsOverlay open={showShortcuts} onClose={onCloseShortcuts} />
      <EditorSettingsDialog
        at={settingsAt}
        settings={settings}
        onClose={onCloseSettings}
        onSaveSettings={onSaveSettings}
        onApplyToAll={onApplyMotion}
      />
    </>
  );
}
