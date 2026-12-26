import { IconArrowsMaximize, IconPointer, IconWaveSine } from "@tabler/icons-react";
import type { EditOp, Zoom } from "../../../../shared/edit";
import { MOVEMENTS, movementOf, movementPatch } from "../../../inspectors/zoom/movement";
import type { MenuItem } from "../../../menu/types";
import type { Picked } from "../../../model/selected";
import type { ShellProps } from "../../../shell/shellProps";
import { choices, icon, nearest, type Choice } from "../parts";
import { labelOf, setter } from "./setter";

const AMOUNTS: Choice<number>[] = [
  ["Gentle", 1.3, "1.3×"],
  ["Normal", 1.6, "1.6×"],
  ["Close", 2.2, "2.2×"],
  ["Very close", 3, "3.0×"],
];

export function zoomItems(p: ShellProps, zoom: Zoom, hits: Picked["hits"]): MenuItem[] {
  const set = setter(p, hits);
  const one = hits.length === 1;
  const follows = zoom.target === "cursor";
  const patch = (v: Partial<Extract<EditOp, { op: "update_zoom" }>>) =>
    set("zoom", (h) => ({ ...v, op: "update_zoom", id: h.zoom.id }));
  return [
    {
      label: "Amount",
      icon: icon(IconArrowsMaximize),
      more: `${zoom.scale.toFixed(1)}×`,
      sub: choices(AMOUNTS, nearest(AMOUNTS, zoom.scale), (scale) => patch({ scale })),
    },
    {
      label: "Movement",
      icon: icon(IconWaveSine),
      more: labelOf(MOVEMENTS, movementOf(zoom)) ?? "Custom",
      sub: MOVEMENTS.map((m) => ({
        label: m.label,
        more: `${(m.inMs / 1000).toFixed(1)} s`,
        on: m.value === movementOf(zoom),
        run: () => patch(movementPatch(m.value)),
      })),
    },
    {
      label: "Follow the cursor",
      icon: icon(IconPointer),
      on: follows,
      run: () => {
        patch({ target: follows ? { fixed: { x: 0.5, y: 0.5 } } : "cursor" });
        p.setAimOn(follows && one);
      },
    },
  ];
}
