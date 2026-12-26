import { IconArrowsMove } from "@tabler/icons-react";
import type { LayoutPresets } from "../../../shared/ipc";
import { Cards } from "../../controls/Controls";
import type { CardOption } from "../../controls/fields/Cards";
import { LayoutPicture } from "./LayoutPicture";
import { boxesFor, LAYOUT_PRESETS, type LayoutChoice } from "./layoutModel";

export function LayoutCards({
  value,
  presets,
  onChange,
  onOwn,
  grip,
}: {
  value: LayoutChoice | null;
  presets: LayoutPresets | null;
  onChange: (v: LayoutChoice) => void;
  onOwn?: () => void;
  grip?: (v: LayoutChoice) => CardOption<LayoutChoice>["grip"];
}) {
  return (
    <Cards
      label="Layout"
      options={LAYOUT_PRESETS.map((l) => ({
        ...l,
        art: <LayoutPicture boxes={boxesFor(l.value, presets)} />,
        grip: grip?.(l.value),
      }))}
      value={value}
      onChange={onChange}
      tail={
        onOwn && (
          <button
            type="button"
            aria-label="Arrange by hand"
            title="Drag the screen and the camera on the picture"
            onClick={onOwn}
          >
            <span className="e-card-art e-card-own">
              <IconArrowsMove size={18} stroke={1.7} />
            </span>
            <span className="e-card-name">By hand</span>
          </button>
        )
      }
    />
  );
}
