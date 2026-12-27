import { MOST_SHEETS } from "../../../../../shared/made/made";
import type { Beyond, Of, On, Pixels, Sheets, Under } from "../../../../../shared/made/types";
import { Slider, SwitchRow } from "../../../../controls/Controls";
import type { Option } from "../../../free/model/options";
import { Pick } from "../../../free/parts/Choice";
import { NumberInput } from "./NumberInput";

export interface PartPlace {
  on: On;
  free: boolean;
}

const BEYOND: Option<Beyond>[] = [
  { value: "stretch", label: "Drawn out" },
  { value: "mirror", label: "Mirrored" },
  { value: "repeat", label: "Repeated" },
  { value: "nothing", label: "Empty" },
];
const OF: Option<Of>[] = [
  { value: "window", label: "The window" },
  { value: "picture", label: "The whole picture" },
  { value: "next", label: "The next clip" },
  { value: "stills", label: "Moments of the video" },
  { value: "words", label: "The words" },
  { value: "tones", label: "Only colours" },
];
const UNDER: Option<Under>[] = [
  { value: "picture", label: "The picture" },
  { value: "next", label: "The next clip" },
  { value: "tone", label: "Its first colour" },
];

export function PixelSet({ v, place, put }: { v: Pixels; place: PartPlace; put: (change: Pixels) => void }) {
  const moves = v.x || v.y || v.x2 || v.y2 || v.smear_x || v.smear_y || v.split_x || v.split_y || v.high;
  return (
    <>
      {place.free && (
        <SwitchRow
          label="Only the words"
          hint="Not the picture behind them"
          on={!!v.words}
          onChange={(words) => put({ words })}
        />
      )}
      {moves && (
        <Pick
          label="Past the edge"
          value={v.beyond ?? "stretch"}
          options={BEYOND}
          onChange={(beyond) => put({ beyond })}
        />
      )}
    </>
  );
}

export function SheetSet({ v, place, put }: { v: Sheets; place: PartPlace; put: (change: Sheets) => void }) {
  const cut = place.on === "cut";
  const [across, down] = v.cells ?? [1, 1];
  const of = v.of ?? "window";
  const under = v.under ?? "picture";
  return (
    <>
      <Pick
        label="On them"
        value={of}
        options={OF.filter(
          (o) => o.value === of || (o.value === "next" ? cut : o.value !== "words" || place.free),
        )}
        onChange={(next) => put({ of: next })}
      />
      <Pick
        label="Behind them"
        value={under}
        options={UNDER.filter((o) => cut || o.value === under || o.value !== "next")}
        onChange={(next) => put({ under: next })}
      />
      <div className="e-three">
        <NumberInput
          whole
          label="How many"
          value={v.many ?? 1}
          onChange={(n) => put({ many: Math.max(1, Math.min(MOST_SHEETS, n)) })}
        />
        <NumberInput
          whole
          label="Cells across"
          value={across}
          onChange={(n) => put({ cells: [Math.max(1, n), down] })}
        />
        <NumberInput
          whole
          label="Cells down"
          value={down}
          onChange={(n) => put({ cells: [across, Math.max(1, n)] })}
        />
      </div>
      <Slider
        label="Camera width"
        min={5}
        max={110}
        step={1}
        value={v.eye ?? 30}
        usual={30}
        formatValue={(n) => `${n}°`}
        onChange={(eye) => put({ eye })}
      />
      <SwitchRow
        label="See-through"
        hint="Each lies over the one before"
        on={!!v.glass}
        onChange={(glass) => put({ glass })}
      />
      {(v.pu || v.pv) && (
        <SwitchRow label="Begin the picture again" on={!!v.wrap} onChange={(wrap) => put({ wrap })} />
      )}
    </>
  );
}
