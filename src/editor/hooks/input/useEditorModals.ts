import { useState } from "react";

export function useEditorModals(blocked: boolean) {
  const [showShortcuts, setShowShortcuts] = useState(false);
  const [showSettings, setShowSettings] = useState(false);

  return {
    dialog: {
      showShortcuts,
      onCloseShortcuts: () => setShowShortcuts(false),
      showSettings,
      onCloseSettings: () => setShowSettings(false),
    },
    shortcutsOpen: showShortcuts,
    modalOpen: showShortcuts || showSettings || blocked,
    openSettings: () => setShowSettings(true),
    toggleShortcuts: () => setShowShortcuts((s) => !s),
  };
}
