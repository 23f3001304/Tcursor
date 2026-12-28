import { useEffect, useState } from "react";
import type { EditDoc } from "../../../shared/edit";
import type { InterfaceSettings, ThemeMode, ZoomSettings } from "../../../hud/settings/settings";
import { Btn, Colors, Segmented, type NamedColor } from "../../controls/Controls";
import { Sheet } from "../dialogs/Sheet";
import type { SettingsAt } from "../../hooks/input/useEditorModals";
import { AiSettings } from "./ai/AiSettings";
import { mirrorToApp } from "./applyUi";
import { MakingSettings } from "./making/MakingSettings";
import { ModelsSettings } from "./models/ModelsSettings";
import { MovementFields } from "./MovementFields";
import { DEFAULT_EXTRAS, DEFAULT_MOTION, DEFAULT_ZOOM } from "./projectDefaults";
import { SettingsNav, type SettingsPage } from "./SettingsNav";
import { ZoomFields, ZoomTuning } from "./ZoomFields";

const THEMES: { value: ThemeMode; label: string }[] = [
  { value: "light", label: "Light" },
  { value: "dark", label: "Dark" },
  { value: "system", label: "System" },
];
const ACCENTS: NamedColor[] = [
  { name: "Red", rgb: [239, 68, 68] },
  { name: "Purple", rgb: [91, 91, 214] },
  { name: "Blue", rgb: [47, 107, 255] },
  { name: "Green", rgb: [16, 185, 129] },
  { name: "Orange", rgb: [245, 158, 11] },
];

type Settings = EditDoc["settings"];

export function ProjectSettings({
  settings,
  onSaveSettings,
  onApplyToAll,
}: {
  settings: Settings;
  onSaveSettings: (next: Settings) => void;
  onApplyToAll: () => void;
}) {
  const { ui, zoom, motion } = settings;
  const setUi = (patch: Partial<InterfaceSettings>) => {
    onSaveSettings({ ...settings, ui: { ...ui, ...patch } });
    if ("theme" in patch || "accent" in patch) void mirrorToApp({ ui: patch });
  };
  const setZoom = (patch: Partial<ZoomSettings>) => {
    onSaveSettings({ ...settings, zoom: { ...zoom, ...patch } });
    if ("auto_apply" in patch) void mirrorToApp({ zoom: patch });
  };
  const reset = () => {
    onSaveSettings({
      ...settings,
      ui: { ...ui, ...DEFAULT_EXTRAS },
      zoom: {
        ...DEFAULT_ZOOM,
        camera_shrink: zoom.camera_shrink,
        camera_shrink_min: zoom.camera_shrink_min,
      },
      motion: DEFAULT_MOTION,
    });
    void mirrorToApp({
      ui: { accent: DEFAULT_EXTRAS.accent },
      zoom: { auto_apply: DEFAULT_ZOOM.auto_apply },
    });
  };
  return (
    <>
      <section className="e-group">
        <h3>Theme</h3>
        <Segmented
          value={ui.theme}
          options={THEMES}
          onChange={(theme) => setUi({ theme })}
          ariaLabel="Theme"
        />
      </section>
      <section className="e-group">
        <h3>Zooms</h3>
        <ZoomFields zoom={zoom} set={setZoom} />
        <ZoomTuning zoom={zoom} set={setZoom} />
      </section>
      <section className="e-group">
        <h3>Movement</h3>
        <MovementFields
          value={motion}
          onChange={(next) => onSaveSettings({ ...settings, motion: next })}
          onApplyToAll={onApplyToAll}
        />
      </section>
      <section className="e-group">
        <h3>Titles and captions</h3>
        <Colors
          label="Accent colour"
          value={ui.accent}
          options={ACCENTS}
          onChange={(accent) => setUi({ accent })}
        />
      </section>
      <section className="e-group">
        <Btn kind="soft" onClick={reset}>
          Reset these settings
        </Btn>
      </section>
    </>
  );
}

const PAGE: Record<SettingsAt, SettingsPage> = {
  "": "general",
  all: "general",
  ai: "ai",
  making: "making",
  voices: "making",
  models: "models",
};

export function EditorSettingsDialog({
  at,
  onClose,
  ...rest
}: {
  at: SettingsAt;
  onClose: () => void;
  settings: Settings;
  onSaveSettings: (next: Settings) => void;
  onApplyToAll: () => void;
}) {
  const [page, setPage] = useState<SettingsPage>(PAGE[at]);
  // While it closes it keeps the page it was on.
  useEffect(() => {
    if (at) setPage(PAGE[at]);
  }, [at]);
  return (
    <Sheet open={at !== ""} title="Settings" size="pages" onClose={onClose}>
      <div className="e-set">
        <SettingsNav page={page} onPage={setPage} />
        <div className="e-dlg-body e-scroll" key={page}>
          {page === "general" && <ProjectSettings {...rest} />}
          {page === "ai" && <AiSettings />}
          {page === "making" && <MakingSettings voices={at === "voices"} />}
          {page === "models" && <ModelsSettings />}
        </div>
      </div>
    </Sheet>
  );
}
