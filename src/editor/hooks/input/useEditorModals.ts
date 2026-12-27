import { useState } from "react";

export function useEditorModals(blocked: boolean) {
  const [showShortcuts, setShowShortcuts] = useState(false);
  const [settings, setSettings] = useState<"" | "all" | "ai">("");

  return {
    dialog: {
      showShortcuts,
      onCloseShortcuts: () => setShowShortcuts(false),
      settingsAt: settings,
      onCloseSettings: () => setSettings(""),
    },
    shortcutsOpen: showShortcuts,
    modalOpen: showShortcuts || settings !== "" || blocked,
    openSettings: () => setSettings("all"),
    openAi: () => setSettings("ai"),
    toggleShortcuts: () => setShowShortcuts((s) => !s),
  };
}
