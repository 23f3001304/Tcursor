import {
  Colors,
  Item,
  Segmented,
  Slider,
  SwitchRow,
  type NamedColor,
} from "../../../editor/controls/Controls";
import type { InterfaceSettings, ThemeMode } from "../settings";
import type { TabProps } from "../SettingsPage";

const THEMES: { value: ThemeMode; label: string }[] = [
  { value: "light", label: "Light" },
  { value: "dark", label: "Dark" },
  { value: "system", label: "System" },
];

const ACCENTS: NamedColor[] = [
  { name: "Red", rgb: [239, 68, 68] },
  { name: "Blue", rgb: [47, 107, 255] },
  { name: "Green", rgb: [16, 185, 129] },
  { name: "Orange", rgb: [245, 158, 11] },
];

export const delayWords = (ms: number): string =>
  ms === 0 ? "In step" : `${Math.abs(ms)} ms ${ms > 0 ? "later" : "earlier"}`;

export function GeneralTab({
  settings,
  set,
  compat,
  onCompat,
}: TabProps & { compat: boolean; onCompat: (on: boolean) => void }) {
  const { ui } = settings;
  const setUi = (patch: Partial<InterfaceSettings>) => set({ ui: { ...ui, ...patch } });
  return (
    <>
      <Item>
        <h3>Theme</h3>
        <Segmented
          value={ui.theme}
          options={THEMES}
          onChange={(theme) => setUi({ theme })}
          ariaLabel="Theme"
        />
        <SwitchRow
          label="Ripples where I click"
          hint="In TCursor itself, not in your videos"
          on={ui.interface_effects}
          onChange={(interface_effects) => setUi({ interface_effects })}
        />
        <SwitchRow
          label="Moving taskbar icon"
          hint="It rests during a recording"
          on={ui.animated_brand}
          onChange={(animated_brand) => setUi({ animated_brand })}
        />
      </Item>
      <Item>
        <h3>Titles and captions</h3>
        <Colors
          label="Accent colour"
          value={ui.accent}
          options={ACCENTS}
          onChange={(accent) => setUi({ accent })}
        />
      </Item>
      <Item>
        <h3>Recording</h3>
        <Slider
          min={-300}
          max={300}
          step={10}
          value={settings.audio_offset_ms}
          onChange={(v) => set({ audio_offset_ms: Math.round(v) })}
          label="Microphone"
          formatValue={delayWords}
        />
        <p>Move your voice if it does not match your lips.</p>
        <SwitchRow
          label="Compatibility recording"
          hint="Slower. Turn it on if a game or an app records as a black picture"
          on={compat}
          onChange={onCompat}
        />
      </Item>
    </>
  );
}
