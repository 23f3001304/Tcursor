import type { LookSetting } from "../../../../shared/looks/catalog";
import type { LookValue } from "../../../../shared/looks/types";
import { Picker, Segmented, Slider } from "../../../controls/Controls";
import { pct } from "../../parts/item";
import { Words } from "../../text/fields/Words";
import { LiveColour } from "./LiveColour";

const MOST_SEGMENTS = 3;
const MOST_LETTERS = 24;
const ONE_LINE = 18;
export const MAX_LETTERS = 400;

export const isShort = ({ name, choices = [] }: LookSetting): boolean =>
  choices.length <= MOST_SEGMENTS &&
  name.length + choices.reduce((n, c) => n + c.name.length, 0) <= MOST_LETTERS;

export function Setting({
  s,
  value,
  onChange,
}: {
  s: LookSetting;
  value: LookValue;
  onChange: (v: LookValue) => Promise<unknown>;
}) {
  switch (s.kind) {
    case "amount":
      return (
        <Slider
          min={0}
          max={100}
          step={1}
          value={Math.round(Number(value) * 100)}
          onChange={(v) => void onChange(v / 100)}
          label={s.name}
          formatValue={pct}
        />
      );
    case "colour":
      return <LiveColour label={s.name} value={String(value)} first={String(s.first)} onChange={onChange} />;
    case "words":
      return (
        <label className="e-worded">
          {s.name}
          <Words
            name={s.name}
            value={String(value)}
            rows={String(s.first).length > ONE_LINE ? 2 : 1}
            max={MAX_LETTERS}
            onChange={onChange}
          />
        </label>
      );
    case "pick": {
      const options = (s.choices ?? []).map((c) => ({ value: c.key, label: c.name }));
      const now = String(value);
      if (!isShort(s)) {
        const label = `${s.name}: ${options.find((o) => o.value === now)?.label ?? now}`;
        return (
          <Picker
            value={now}
            options={options}
            onChange={(v) => void onChange(v)}
            ariaLabel={s.name}
            label={label}
          />
        );
      }
      return (
        <div className="e-choice">
          <span>{s.name}</span>
          <Segmented value={now} options={options} onChange={(v) => void onChange(v)} ariaLabel={s.name} />
        </div>
      );
    }
  }
}
