import { IconPlus } from "@tabler/icons-react";
import type { Carry } from "../../timeline/add/useCarry";
import { keyOf, type Thing } from "../../timeline/model/things";
import { WaveArt } from "./WaveArt";
import type { Trials } from "./useTrial";

// Press a card to listen, drag it onto the timeline, or add it with the plus.
export function SoundCards({
  label,
  things,
  says,
  trials,
  carry,
  onAdd,
}: {
  label: string;
  things: readonly Thing[];
  says?: (t: Thing) => string;
  trials: Trials;
  carry: Carry;
  onAdd: (t: Thing) => void;
}) {
  return (
    <div className="e-sounds" role="group" aria-label={label} data-name={label}>
      {things.map((t) => {
        const key = keyOf(t);
        const on = trials.now?.key === key;
        const { kind, style, wave } = t.sound!;
        const more = says?.(t);
        return (
          <div key={key} className="e-sound">
            <button
              type="button"
              className="e-sound-play"
              aria-label={`${on ? "Stop" : "Listen to"} ${t.name}`}
              aria-pressed={on}
              {...carry.bind(t)}
              onClick={() => trials.press(key, { kind, style })}
            >
              <span className="e-card-art">
                <WaveArt wave={wave} secs={on ? trials.now?.secs : undefined} />
                {on && <b />}
              </span>
              <span className="e-card-name">{t.name}</span>
              {more && <small>{more}</small>}
            </button>
            <button
              type="button"
              className="e-sound-add"
              aria-label={`Add ${t.name}`}
              title="Add at the playhead"
              onClick={() => onAdd(t)}
            >
              <IconPlus size={15} stroke={2} />
            </button>
          </div>
        );
      })}
    </div>
  );
}
