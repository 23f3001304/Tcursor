import { IconPlayerPlayFilled, IconPlayerStopFilled } from "@tabler/icons-react";
import type { Voice } from "../../../../shared/ipc/voice";
import type { Trials } from "../useTrial";

const tongues = new Intl.DisplayNames(["en"], { type: "language" });
function about(v: Voice): string {
  const [tongue, land] = v.language.split("-");
  const speaks = tongue && [tongues.of(tongue), land].filter(Boolean).join(" ");
  return [v.about, speaks].filter(Boolean).join(", ");
}

// Everybody who can speak. The play button says a short sentence with that voice.
export function VoiceList({
  voices,
  value,
  onChange,
  trials,
}: {
  voices: readonly Voice[];
  value: string;
  onChange: (name: string) => void;
  trials: Trials;
}) {
  return (
    <div className="e-voices" role="radiogroup" aria-label="Voice">
      {voices.map((v) => {
        const key = `voice-${v.name}`;
        const on = trials.now?.key === key;
        const Icon = on ? IconPlayerStopFilled : IconPlayerPlayFilled;
        return (
          <div key={v.name} data-on={v.name === value}>
            <button
              type="button"
              className="play"
              aria-label={`${on ? "Stop" : "Listen to"} ${v.name}`}
              onClick={() => trials.press(key, { voice: v.name })}
            >
              <Icon size={13} />
            </button>
            <button
              type="button"
              className="who"
              role="radio"
              aria-checked={v.name === value}
              onClick={() => onChange(v.name)}
            >
              <span>{v.name}</span>
              <small>{about(v)}</small>
            </button>
          </div>
        );
      })}
    </div>
  );
}
