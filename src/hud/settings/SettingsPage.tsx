import { useLayoutEffect, useRef, useState } from "react";
import { Rise, Segmented } from "../../editor/controls/Controls";
import "../../editor/panels/pages.css";
import "../../editor/inspectors/items.css";
import "../../editor/shell/side/side.css";
import type { Settings } from "./settings";
import { CursorTab } from "./tabs/CursorTab";
import { GeneralTab } from "./tabs/GeneralTab";
import { KeysTab } from "./tabs/KeysTab";
import { LayoutTab } from "./tabs/LayoutTab";
import { ZoomTab } from "./tabs/ZoomTab";

export interface TabProps {
  settings: Settings;
  set: (patch: Partial<Settings>) => void;
}

const TABS = [
  { value: "general", label: "General" },
  { value: "zoom", label: "Zoom" },
  { value: "cursor", label: "Cursor" },
  { value: "layout", label: "Layout" },
  { value: "keys", label: "Keys" },
] as const;

type Tab = (typeof TABS)[number]["value"];

export function SettingsPage({
  settings,
  onSave,
  compat,
  onCompat,
  paper,
}: {
  settings: Settings;
  onSave: (next: Settings) => void;
  compat: boolean;
  onCompat: (on: boolean) => void;
  paper: string;
}) {
  const [tab, setTab] = useState<Tab>("general");
  const roll = useRef<HTMLDivElement>(null);
  useLayoutEffect(() => {
    if (roll.current) roll.current.scrollTop = 0;
  }, [tab]);
  const p: TabProps = { settings, set: (patch) => onSave({ ...settings, ...patch }) };
  return (
    <>
      <div className="h-tabs">
        <Segmented value={tab} options={[...TABS]} onChange={setTab} ariaLabel="Settings pages" />
      </div>
      <div className="e-roll" ref={roll}>
        <Rise id={tab}>
          {tab === "general" && <GeneralTab {...p} compat={compat} onCompat={onCompat} />}
          {tab === "zoom" && <ZoomTab {...p} />}
          {tab === "cursor" && <CursorTab {...p} paper={paper} />}
          {tab === "layout" && <LayoutTab {...p} paper={paper} />}
          {tab === "keys" && <KeysTab {...p} />}
        </Rise>
      </div>
    </>
  );
}
