import { IconChevronLeft, IconFolder, IconMinus, IconSettings, IconX } from "@tabler/icons-react";
import { Btn } from "../../editor/controls/Controls";

const LINE = { size: 18, stroke: 1.8 };

export function CardHead({
  title,
  onBack,
  onRecordings,
  onSettings,
  onMinimize,
  onClose,
}: {
  title: string;
  onBack?: () => void;
  onRecordings: () => void;
  onSettings: () => void;
  onMinimize: () => void;
  onClose: () => void;
}) {
  return (
    <header className="h-head" data-tauri-drag-region>
      {onBack && <Btn label="Back" icon={<IconChevronLeft {...LINE} />} onClick={onBack} />}
      <h1 data-tauri-drag-region>{title}</h1>
      {!onBack && (
        <>
          <Btn label="Recordings" icon={<IconFolder {...LINE} />} onClick={onRecordings} />
          <Btn label="Settings" icon={<IconSettings {...LINE} />} onClick={onSettings} />
          <i />
        </>
      )}
      <Btn label="Minimise" icon={<IconMinus {...LINE} />} onClick={onMinimize} />
      <Btn label="Close" icon={<IconX {...LINE} />} onClick={onClose} />
    </header>
  );
}
