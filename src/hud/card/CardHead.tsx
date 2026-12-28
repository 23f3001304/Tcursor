import {
  IconChevronLeft,
  IconFolder,
  IconMinus,
  IconPointerBolt,
  IconSettings,
  IconX,
} from "@tabler/icons-react";
import { Btn } from "../../editor/controls/Controls";

const LINE = { size: 18, stroke: 1.8 };

export function CardHead({
  title,
  onBack,
  onDemo,
  onRecordings,
  onSettings,
  onMinimize,
  onClose,
}: {
  title: string;
  onBack?: () => void;
  onDemo: () => void;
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
          <Btn label="Let TCursor record a demo" icon={<IconPointerBolt {...LINE} />} onClick={onDemo} />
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
