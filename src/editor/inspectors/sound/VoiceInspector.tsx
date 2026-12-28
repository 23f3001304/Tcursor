import { useState } from "react";
import type { EditOp, SoundItem } from "../../../shared/edit";
import { sayOf } from "../../../shared/sound/speech";
import type { Say, Speech } from "../../../shared/sound/types";
import { Btn, Disclosure, Item, Picker, Slider, SwitchRow } from "../../controls/Controls";
import { sayAll, stopSaying, useSaying, useSpeakers } from "../../hooks/make/saying";
import { Doing } from "../../panels/captions/Doing";
import { HowFields } from "../../panels/sound/say/HowFields";
import type { ItemProps, PatchOf } from "../parts/item";
import { Seconds } from "../parts/Seconds";
import { loudText, MOST_GAIN, USUAL } from "./soundModel";

export interface VoicePage extends ItemProps {
  sound: SoundItem;
  folder: string;
  run: (op: EditOp) => void;
  onRemove: () => void;
}

export function VoiceInspector({ sound, ids, onApply, folder, run, onRemove }: VoicePage) {
  const upd = (patch: PatchOf<"update_sound">) =>
    void onApply({ op: "update_sound", id: sound.id, ...patch });
  return (
    <>
      {ids.length === 1 && sound.speech && (
        <Again
          speech={sound.speech}
          folder={folder}
          keep={(speech) => run({ op: "update_sound", id: sound.id, speech })}
        />
      )}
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
        <SwitchRow label="Muted" on={!!sound.muted} onChange={(muted) => upd({ muted })} />
        <p>Music goes down by itself while it speaks.</p>
      </Item>
      <Item>
        <Btn kind="soft" onClick={() => run({ op: "caption_speech" })}>
          Captions from what is said
        </Btn>
        <Disclosure id="voice-item">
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

// The text and who says it. What is changed here is heard once it is said again.
function Again({ speech, folder, keep }: { speech: Speech; folder: string; keep: (s: Speech) => void }) {
  const { who } = useSpeakers();
  const { now, error } = useSaying();
  const [change, setChange] = useState<Partial<Say>>({});
  const of: Say = { ...sayOf(speech), ...change };
  const names = [...new Set([...(who?.voices.map((v) => v.name) ?? []), of.voice ?? ""])].filter(Boolean);
  const edit = (more: Partial<Say>) => setChange({ ...change, ...more });
  const again = async () => {
    // One block stays one block, whatever lines it was typed in.
    const [said] = await sayAll(folder, { ...of, say: of.say.replace(/\s+/g, " ") });
    if (!said) return;
    setChange({});
    keep(said);
  };
  return (
    <Item>
      <textarea
        className="e-input"
        data-name="Words"
        aria-label="What is said"
        rows={5}
        spellCheck
        value={of.say}
        onChange={(e) => edit({ say: e.target.value })}
        onKeyDown={(e) => e.stopPropagation()}
      />
      <Picker
        value={of.voice ?? ""}
        options={names.map((name) => ({ value: name, label: name }))}
        onChange={(voice) => edit({ voice })}
        ariaLabel="Voice"
      />
      <HowFields of={of} told={!!who?.voices.find((v) => v.name === of.voice)?.told} onChange={edit} />
      {now ? (
        <>
          <Doing label={now.line} pct={now.part * 100} />
          <Btn kind="soft" onClick={() => void stopSaying()}>
            Stop
          </Btn>
        </>
      ) : (
        <Btn
          kind="solid"
          disabled={!Object.keys(change).length || !of.say.trim()}
          onClick={() => void again()}
        >
          Say it again
        </Btn>
      )}
      {error && (
        <p className="e-err" role="alert">
          {error}
        </p>
      )}
      {speech.guessed && (
        <p>This voice does not tell when it says a word, so the times of its words can be a little off.</p>
      )}
    </Item>
  );
}
