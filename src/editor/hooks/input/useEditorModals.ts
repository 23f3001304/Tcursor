import { useState } from "react";

// Where the settings open, if they are open.
export type SettingsAt = "" | "all" | "ai" | "making" | "voices" | "models";

export function useEditorModals(blocked: boolean) {
  const [showShortcuts, setShowShortcuts] = useState(false);
  const [settings, setSettings] = useState<SettingsAt>("");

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
    openMaking: () => setSettings("making"),
    openVoices: () => setSettings("voices"),
    openModels: () => setSettings("models"),
    toggleShortcuts: () => setShowShortcuts((s) => !s),
  };
}
