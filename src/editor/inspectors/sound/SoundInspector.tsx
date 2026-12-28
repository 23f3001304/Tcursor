import { IconPlayerPlay, IconPlayerStop } from "@tabler/icons-react";
import type { SoundItem } from "../../../shared/edit";
import { SOUNDS, soundOf } from "../../../shared/sound/catalog";
import { Btn, Disclosure, Item, Picker, Slider, SwitchRow } from "../../controls/Controls";
import { useTrial } from "../../panels/sound/useTrial";
import type { Span } from "../../timeline/model/blocks";
import { pct, type ItemProps, type PatchOf } from "../parts/item";
import { Seconds } from "../parts/Seconds";
import { Times } from "../parts/Times";
import { longest, loudText, MOST_GAIN, pitchText, trialOf, USUAL } from "./soundModel";

export interface SoundPage extends ItemProps {
  sound: SoundItem;
  volume: number;
  playing: boolean;
  onRemove: () => void;
}

export function SoundInspector({ sound, ids, room, onApply, volume, playing, onRemove }: SoundPage) {
  const trials = useTrial(volume, playing);
  const entry = soundOf(sound.kind);
  const upd = (patch: PatchOf<"update_sound">) =>
    void onApply({ op: "update_sound", id: sound.id, ...patch });
  const one = ids.length === 1;
  const most = longest(sound);
  // An effect has its own longest time, whatever room there is.
  const free: Span | null = room && {
    s: Math.max(room.s, sound.end_ms - most),
    e: Math.min(room.e, sound.start_ms + most),
  };
  return (
    <>
      <Item>
        <p>{entry?.say ?? "This version of TCursor does not know this sound, so it is not heard."}</p>
        <div className="e-pair">
          <Btn
            kind="soft"
            icon={trials.now ? <IconPlayerStop size={15} /> : <IconPlayerPlay size={15} />}
            onClick={() => trials.press(sound.id, trialOf(sound))}
          >
            {trials.now ? "Stop" : "Listen"}
          </Btn>
          <Btn
            kind="soft"
            title="The same sound, made a little differently"
            onClick={() => upd({ take: (sound.take ?? 0) + 1 })}
          >
            Another take
          </Btn>
        </div>
      </Item>
      <Item>
        <Slider
          min={0}
          max={MOST_GAIN * 100}
          step={5}
          value={Math.round((sound.gain ?? USUAL.gain) * 100)}
          onChange={(v) => upd({ gain: v / 100 })}
          label="Volume"
          formatValue={loudText}
          usual={100}
        />
        <Slider
          min={0}
          max={100}
          step={5}
          value={Math.round((sound.strength ?? USUAL.strength) * 100)}
          onChange={(v) => upd({ strength: v / 100 })}
          label="Strength"
          formatValue={pct}
          usual={USUAL.strength * 100}
        />
        <Slider
          min={-12}
          max={12}
          step={1}
          value={sound.pitch ?? USUAL.pitch}
          onChange={(pitch) => upd({ pitch })}
          label="Pitch"
          formatValue={pitchText}
          usual={0}
        />
        <SwitchRow label="Muted" on={!!sound.muted} onChange={(muted) => upd({ muted })} />
      </Item>
      <Item>
        <Disclosure id="sound-item" start>
          <Seconds
            label="Fade in"
            ms={sound.fade_in_ms ?? 0}
            onChange={(fade_in_ms) => upd({ fade_in_ms })}
          />
          <Seconds
            label="Fade out"
            ms={sound.fade_out_ms ?? 0}
            onChange={(fade_out_ms) => upd({ fade_out_ms })}
          />
          {one && (
            <Times
              s={sound.start_ms}
              e={sound.end_ms}
              room={free}
              onStart={(start_ms) => upd({ start_ms })}
              onEnd={(end_ms) => upd({ end_ms })}
            />
          )}
        </Disclosure>
      </Item>
      <Item>
        <Picker
          value={sound.kind}
          options={SOUNDS.map((e) => ({ value: e.key, label: e.name, title: e.say }))}
          onChange={(kind) => upd({ kind })}
          ariaLabel="Swap for another sound"
          label="Swap for another"
        />
        <Btn kind="soft" onClick={onRemove}>
          Remove
        </Btn>
      </Item>
    </>
  );
}
