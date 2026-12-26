import type { EditDoc } from "../../../shared/edit";
import { Btn, Disclosure, Item, Slider } from "../../controls/Controls";
import { Glyph } from "../../shell/glyphs/Glyph";

const pct = (v: number) => (v > 0 ? `${Math.round(v)}%` : "Off");

const timing = (v: number) => (v === 0 ? "In time" : `${v > 0 ? "+" : ""}${v} ms`);

export function SoundPanel({
  settings,
  mic,
  system,
  onChange,
}: {
  settings: EditDoc["settings"];
  mic: boolean;
  system: boolean;
  onChange: (next: EditDoc["settings"]) => void;
}) {
  const set = (patch: Partial<EditDoc["settings"]>) => onChange({ ...settings, ...patch });
  if (!mic && !system)
    return (
      <Item className="e-blank">
        <span className="e-tile t-sound lit">
          <Glyph of="sound" size={34} />
        </span>
        <p>This recording has no sound. Turn on the microphone or the computer sound before the next take.</p>
      </Item>
    );
  const volume = (label: string, value: number, keep: (v: number) => void) => (
    <Slider
      min={0}
      max={150}
      step={5}
      value={Math.round(value * 100)}
      onChange={(v) => keep(v / 100)}
      label={label}
      formatValue={pct}
    />
  );
  return (
    <>
      <Item>
        {mic && volume("Microphone", settings.audio_mic_volume, (v) => set({ audio_mic_volume: v }))}
        {system && volume("Computer", settings.audio_sys_volume, (v) => set({ audio_sys_volume: v }))}
      </Item>
      <Item>
        <Disclosure id="sound" start>
          <Slider
            min={-300}
            max={300}
            step={10}
            value={settings.audio_offset_ms}
            onChange={(v) => set({ audio_offset_ms: v })}
            label="Voice timing"
            formatValue={timing}
          />
          <p>If your voice comes before the picture, move this right. If it comes after, move it left.</p>
          <Btn
            kind="soft"
            onClick={() => set({ audio_offset_ms: 0, audio_mic_volume: 1, audio_sys_volume: 1 })}
          >
            Reset sound
          </Btn>
        </Disclosure>
      </Item>
    </>
  );
}
