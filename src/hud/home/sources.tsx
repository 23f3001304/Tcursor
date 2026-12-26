import {
  IconAppWindow,
  IconDeviceDesktop,
  IconMicrophone,
  IconVideo,
  IconVolume,
  type IconProps,
} from "@tabler/icons-react";
import { cleanDeviceLabel, parseTarget, type DisplayInfo } from "../devices/selectDevices";
import type { RowMenu } from "../parts/SourceRow";

const LINE: IconProps = { size: 18, stroke: 1.9, "aria-hidden": true };

export const SOURCE_ICONS = {
  screen: <IconDeviceDesktop {...LINE} />,
  window: <IconAppWindow {...LINE} />,
  camera: <IconVideo {...LINE} />,
  mic: <IconMicrophone {...LINE} />,
  sound: <IconVolume {...LINE} />,
};

interface Device {
  id: string;
  label: string;
}

export function targetWords(targets: DisplayInfo[], id: string | null) {
  const at = targets.findIndex((t) => t.id === id);
  if (at < 0) return { name: "Screen", note: "Choose what to record", window: false };
  const t = parseTarget(targets[at], at);
  if (t.window) return { name: "Window", note: t.name, window: true };
  const several = targets.filter((x) => x.kind !== "window").length > 1;
  return { name: several ? t.name : "Screen", note: t.size ?? t.name, window: false };
}

export function deviceMenu(
  list: readonly Device[] | null,
  value: string | null,
  onPick: (id: string) => void,
): RowMenu | undefined {
  if (!list?.length) return undefined;
  return { options: list.map((d) => ({ id: d.id, label: cleanDeviceLabel(d.label) })), value, onPick };
}

export function deviceNote(list: readonly Device[] | null, id: string | null, none: string): string {
  if (!list) return "Looking for one";
  if (!list.length) return none;
  return cleanDeviceLabel((list.find((d) => d.id === id) ?? list[0]).label);
}
