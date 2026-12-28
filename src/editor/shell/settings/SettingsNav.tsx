import { IconAdjustmentsHorizontal, IconDownload, IconMessage2, IconPhoto } from "@tabler/icons-react";
import { motion } from "motion/react";
import { SOFT } from "../../controls/springs";
import { useFar, useModels } from "../../hooks/models/models";
import "./settings.css";

export type SettingsPage = "general" | "ai" | "making" | "models";

const PAGES: { page: SettingsPage; label: string; Icon: typeof IconPhoto }[] = [
  { page: "general", label: "General", Icon: IconAdjustmentsHorizontal },
  { page: "ai", label: "AI that edits", Icon: IconMessage2 },
  { page: "making", label: "Pictures and voices", Icon: IconPhoto },
  { page: "models", label: "AI models", Icon: IconDownload },
];

// How far the downloads are is seen on every page of the settings.
function Coming() {
  const far = useFar();
  const packs = useModels()?.packs ?? [];
  const now = packs.find((p) => p.state === "fetching");
  if (!now) return null;
  const part = far?.key === now.key ? far.far : now.have / now.bytes;
  return <small>{`${Math.floor(part * 100)}%`}</small>;
}

export function SettingsNav({ page, onPage }: { page: SettingsPage; onPage: (p: SettingsPage) => void }) {
  return (
    <nav className="e-set-nav" aria-label="Settings">
      {PAGES.map(({ page: own, label, Icon }) => (
        <button
          key={own}
          type="button"
          aria-current={own === page ? "page" : undefined}
          onClick={() => onPage(own)}
        >
          {own === page && <motion.i layoutId="e-set-on" transition={SOFT} />}
          <Icon size={18} stroke={1.8} aria-hidden />
          <span>{label}</span>
          {own === "models" && <Coming />}
        </button>
      ))}
    </nav>
  );
}
