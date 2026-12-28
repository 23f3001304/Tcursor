import { useEffect, useState } from "react";
import { getCurrentWindow, LogicalSize } from "@tauri-apps/api/window";
import { setCapturable, getLaunchProject, getSettings } from "./shared/ipc";
import { applyTheme } from "./hud/preferences/applyTheme";
import { Hud } from "./hud/Hud";
import { hudSize } from "./hud/window/hudSize";
import { Editor } from "./editor/Editor";
import { openEditorWindow } from "./editor/shell/window/editorWindow";
import { Asks } from "./shared/asks/Asks";
import { InterfaceEffects } from "./editor/effects/InterfaceEffects";

const card = hudSize("idle");

type View = { v: "hud" } | { v: "editor"; folder: string };

const safe = async (fn: () => Promise<unknown>) => {
  try {
    await fn();
  } catch {}
};

export function App() {
  const [view, setView] = useState<View>({ v: "hud" });
  const win = getCurrentWindow();

  const openEditor = async (folder: string) => {
    await safe(openEditorWindow);
    await safe(() => setCapturable(true));
    setView({ v: "editor", folder });
  };

  const closeEditor = async () => {
    await safe(() => setCapturable(false));
    await safe(() => win.setAlwaysOnTop(true));
    await safe(() => win.setResizable(false));
    await safe(() => win.setMinSize(null));
    await safe(() => win.setSize(new LogicalSize(card.width, card.height)));
    await safe(() => win.center());
    setView({ v: "hud" });
  };

  useEffect(() => {
    getSettings()
      .then((s) => applyTheme(s.ui.theme, s.ui.accent))
      .catch(() => {});
    getLaunchProject()
      .then((folder) => {
        if (folder) void openEditor(folder);
      })
      .catch(() => {});
  }, []);

  return view.v === "editor" ? (
    <>
      <Editor folder={view.folder} onClose={closeEditor} />
      <InterfaceEffects />
      <Asks />
    </>
  ) : (
    <Hud onEdit={openEditor} />
  );
}
