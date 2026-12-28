import type { EditDoc } from "../../../shared/edit";
import type { Objects } from "../../hooks/doc/useObjects";
import type { SettingsAt } from "../../hooks/input/useEditorModals";
import { ShortcutsOverlay } from "./ShortcutsOverlay";
import { EditorSettingsDialog } from "../settings/EditorSettingsDialog";

export function EditorDialogs({
  settings,
  objects,
  showShortcuts,
  onCloseShortcuts,
  settingsAt,
  onCloseSettings,
  onSaveSettings,
  onApplyMotion,
}: {
  settings: EditDoc["settings"];
  objects: Objects;
  showShortcuts: boolean;
  onCloseShortcuts: () => void;
  settingsAt: SettingsAt;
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
        objects={objects}
        onClose={onCloseSettings}
        onSaveSettings={onSaveSettings}
        onApplyToAll={onApplyMotion}
      />
    </>
  );
}
