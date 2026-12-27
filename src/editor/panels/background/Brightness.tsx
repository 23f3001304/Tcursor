import type { EditDoc } from "../../../shared/edit";
import { Item } from "../../controls/Controls";
import { Share } from "../../inspectors/free/parts/Share";
import { AS_RECORDED } from "../../stage/canvas/previewCanvas";

const BRIGHTEST = 2;

const Light = ({
  label,
  value,
  onChange,
}: {
  label: string;
  value: number;
  onChange: (v: number) => void;
}) => <Share label={label} value={value} max={BRIGHTEST} usual={1} onChange={onChange} />;

// Every layer of the picture by itself. Words have theirs on their own page.
export function Brightness({
  settings,
  webcam,
  save,
}: {
  settings: EditDoc["settings"];
  webcam: boolean;
  save: (patch: Partial<EditDoc["settings"]>) => void;
}) {
  const { background: bg } = settings;
  const light = settings.light ?? AS_RECORDED;
  return (
    <Item>
      <h3>Brightness</h3>
      <Light
        label="Video"
        value={light.window}
        onChange={(window) => save({ light: { ...light, window } })}
      />
      <Light
        label="Background"
        value={1 - bg.dim}
        onChange={(v) => save({ background: { ...bg, dim: 1 - v } })}
      />
      {webcam && (
        <Light
          label="Webcam"
          value={light.camera}
          onChange={(camera) => save({ light: { ...light, camera } })}
        />
      )}
    </Item>
  );
}
