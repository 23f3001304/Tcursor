import type { SoundItem } from "../../../shared/edit";
import { STYLES, styleOf } from "../../../shared/sound/catalog";
import type { Music, MusicChange } from "../../../shared/sound/types";
import { Btn, Disclosure, Item, Picker, Slider, SwitchRow } from "../../controls/Controls";
import type { ItemProps, PatchOf } from "../parts/item";
import { Seconds } from "../parts/Seconds";
import { Times } from "../parts/Times";
import { KEYS, loudText, MOST_GAIN, STYLE_KEY, USUAL } from "./soundModel";

export interface MusicPage extends ItemProps {
  sound: SoundItem;
  // The moment under the playhead.
  now: () => number;
  onRemove: () => void;
}

export function MusicInspector({ sound, ids, room, onApply, now, onRemove }: MusicPage) {
  const music: Music = sound.music ?? { style: STYLES[0].key };
  const style = styleOf(music.style);
  const upd = (patch: PatchOf<"update_sound">) =>
    void onApply({ op: "update_sound", id: sound.id, ...patch });
  const write = (change: MusicChange) => upd({ music: change });
  const hits = music.hits ?? [];
  const usual = style?.bpm ?? 100;
  return (
    <>
      <Item>
        <Picker
          value={music.style}
          options={STYLES.map((s) => ({ value: s.key, label: s.name, title: s.say }))}
          onChange={(key) => write({ style: key })}
          ariaLabel="Style"
        />
        <p>{style?.say}</p>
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
        <p>It goes down by itself while somebody speaks.</p>
        <SwitchRow label="Muted" on={!!sound.muted} onChange={(muted) => upd({ muted })} />
      </Item>
      <Item>
        <Slider
          min={60}
          max={180}
          step={1}
          value={Math.round(music.bpm ?? usual)}
          onChange={(bpm) => write({ bpm: bpm === usual ? null : bpm })}
          label="Beats a minute"
          usual={usual}
        />
        <Picker
          value={KEYS.find((k) => k.value === music.key)?.value ?? STYLE_KEY}
          options={KEYS}
          onChange={(key) => write({ key: key === STYLE_KEY ? null : key })}
          ariaLabel="Key"
        />
        <Btn
          kind="soft"
          title="The same style with another tune"
          onClick={() => upd({ take: (sound.take ?? 0) + 1 })}
        >
          Another take
        </Btn>
      </Item>
      {ids.length === 1 && (
        <Item>
          <p>
            {hits.length
              ? `${hits.length} moment${hits.length > 1 ? "s" : ""} on which a bar begins with a hit.`
              : "Let a bar begin with a hit on a moment that matters."}
          </p>
          <div className="e-pair">
            <Btn kind="soft" onClick={() => write({ hits: [...hits, Math.round(now())] })}>
              Hit at the playhead
            </Btn>
            <Btn kind="soft" disabled={!hits.length} onClick={() => write({ hits: null })}>
              No hits
            </Btn>
          </div>
        </Item>
      )}
      <Item>
        <Disclosure id="music-item" start>
          <SwitchRow
            label="Whole video"
            hint={sound.whole ? "Begins and ends with it" : undefined}
            on={!!sound.whole}
            onChange={(whole) => upd({ whole })}
          />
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
          <Times
            s={sound.start_ms}
            e={sound.end_ms}
            room={sound.whole ? null : room}
            onStart={(start_ms) => upd({ start_ms })}
            onEnd={(end_ms) => upd({ end_ms })}
          />
        </Disclosure>
      </Item>
      <Item>
        <Btn kind="soft" onClick={onRemove}>
          Remove
        </Btn>
      </Item>
    </>
  );
}
