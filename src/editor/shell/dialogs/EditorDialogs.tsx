import type { EditDoc } from "../../../shared/edit";
import { ShortcutsOverlay } from "./ShortcutsOverlay";
import { EditorSettingsDialog } from "../settings/EditorSettingsDialog";

export function EditorDialogs({
  settings,
  showShortcuts,
  onCloseShortcuts,
  showSettings,
  onCloseSettings,
  onSaveSettings,
  onApplyMotion,
}: {
  settings: EditDoc["settings"];
  showShortcuts: boolean;
  onCloseShortcuts: () => void;
  showSettings: boolean;
  onCloseSettings: () => void;
  onSaveSettings: (s: EditDoc["settings"]) => void;
  onApplyMotion: () => void;
}) {
  return (
    <>
      <ShortcutsOverlay open={showShortcuts} onClose={onCloseShortcuts} />
      <EditorSettingsDialog
        open={showSettings}
        settings={settings}
        onClose={onCloseSettings}
        onSaveSettings={onSaveSettings}
        onApplyToAll={onApplyMotion}
      />
    </>
  );
}
