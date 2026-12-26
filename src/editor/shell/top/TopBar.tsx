import type { ReactNode } from "react";
import {
  IconArrowBackUp,
  IconArrowForwardUp,
  IconAspectRatio,
  IconChevronLeft,
  IconDots,
  IconSettings,
} from "@tabler/icons-react";
import type { Aspect } from "../../../shared/edit";
import { Btn } from "../../controls/Controls";
import { below, useMenu } from "../../menu/MenuHost";
import type { MenuSpec } from "../../menu/types";
import { shapeItems, shapeName } from "./videoShape";
import { WindowButtons } from "./WindowButtons";

export function TopBar({
  name,
  onBack,
  onUndo,
  onRedo,
  canUndo,
  canRedo,
  aspect,
  onAspect,
  locked,
  more,
  onSettings,
  children,
}: {
  name: string;
  onBack: () => void;
  onUndo: () => void;
  onRedo: () => void;
  canUndo: boolean;
  canRedo: boolean;
  aspect: Aspect;
  onAspect: (a: Aspect) => void;
  locked: boolean;
  more: () => MenuSpec;
  onSettings: () => void;
  children: ReactNode;
}) {
  const menu = useMenu();
  return (
    <header className="e-top" data-tauri-drag-region>
      <Btn label="Back to the recorder" icon={<IconChevronLeft size={18} />} onClick={onBack} />
      <b>{name}</b>
      <i data-tauri-drag-region />
      <Btn
        label="Undo"
        title="Undo (Ctrl Z)"
        icon={<IconArrowBackUp size={18} />}
        disabled={!canUndo}
        onClick={onUndo}
      />
      <Btn
        label="Redo"
        title="Redo (Ctrl Shift Z)"
        icon={<IconArrowForwardUp size={18} />}
        disabled={!canRedo}
        onClick={onRedo}
      />
      <Btn
        kind="e-shape"
        title="Shape of the video"
        disabled={locked}
        icon={<IconAspectRatio size={17} stroke={1.7} />}
        onClick={(e) =>
          menu.open(below(e.currentTarget), {
            title: "Shape of the video",
            hint: "Find a shape",
            items: shapeItems(aspect, onAspect),
          })
        }
      >
        {shapeName(aspect)}
      </Btn>
      <Btn
        label="Settings"
        title="Settings"
        icon={<IconSettings size={18} stroke={1.7} />}
        onClick={onSettings}
      />
      <Btn
        label="More"
        icon={<IconDots size={18} />}
        onClick={(e) => menu.open(below(e.currentTarget), more())}
      />
      {children}
      <WindowButtons />
    </header>
  );
}
