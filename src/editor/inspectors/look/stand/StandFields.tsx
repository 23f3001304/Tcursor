import type { LookEntry } from "../../../../shared/looks/catalog";
import type { Look, LookChange, Stand } from "../../../../shared/looks/types";
import { Btn, Disclosure, Item, Slider } from "../../../controls/Controls";
import { Share } from "../../free/parts/Share";
import { placeNote, wholeStand } from "./stand";

const SMALLEST = 0.3;
const LARGEST = 3;
const BRIGHTEST = 2;
const FAR = 50;
const HALF_TURN = 180;

interface Props {
  look: Look;
  entry: LookEntry;
  // What stands there, and whether the picture behind it is dimmed from here too.
  what?: string;
  dims?: boolean;
  send: (change: LookChange) => Promise<unknown>;
}

// How far words stand from where the look puts them, in hundredths of the picture.
function Away({ label, value, onChange }: { label: string; value: number; onChange: (v: number) => void }) {
  const now = Math.round(value * 100);
  return (
    <Slider
      min={Math.min(-FAR, now)}
      max={Math.max(FAR, now)}
      step={1}
      value={now}
      usual={0}
      onChange={(v) => onChange(v / 100)}
      label={label}
      formatValue={(v) => `${v > 0 ? "+" : ""}${v}%`}
    />
  );
}

export function StandFields({ look, entry, what = "Words", dims = true, send }: Props) {
  const s = wholeStand(entry, look.stand);
  const set = (stand: Stand) => send({ stand });
  return (
    <Item>
      <h3>{what}</h3>
      <Share label="Opacity" value={s.alpha} usual={1} onChange={(alpha) => set({ alpha })} />
      <Share
        label="Brightness"
        value={s.light}
        max={BRIGHTEST}
        usual={1}
        onChange={(light) => set({ light })}
      />
      <Share
        label="Size"
        value={s.size}
        min={SMALLEST}
        max={LARGEST}
        usual={1}
        onChange={(size) => set({ size })}
      />
      {dims && (
        <>
          <Share
            label="Dim the picture"
            value={s.dark}
            usual={entry.behind?.dark ?? 0}
            onChange={(dark) => set({ dark })}
          />
          <Share
            label="Blur the picture"
            value={s.soft}
            usual={entry.behind?.soft ?? 0}
            onChange={(soft) => set({ soft })}
          />
        </>
      )}
      <Disclosure id="look-place" label="Place" note={placeNote(s)}>
        <Away label="Left and right" value={s.at[0]} onChange={(x) => void set({ at: [x, s.at[1]] })} />
        <Away label="Up and down" value={s.at[1]} onChange={(y) => void set({ at: [s.at[0], y] })} />
        <Slider
          min={-HALF_TURN}
          max={HALF_TURN}
          step={1}
          value={Math.round(s.turn)}
          usual={0}
          onChange={(turn) => void set({ turn })}
          label="Turn"
          formatValue={(v) => `${v}°`}
        />
        <Btn
          kind="soft"
          disabled={!placeNote(s)}
          onClick={() => void send({ stand: { at: null, turn: null } })}
        >
          Back to its place
        </Btn>
      </Disclosure>
    </Item>
  );
}
