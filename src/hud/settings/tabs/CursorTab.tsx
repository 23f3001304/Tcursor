import {
  Colors,
  Disclosure,
  Item,
  Shelf,
  Slider,
  SwitchRow,
  rgbCss,
} from "../../../editor/controls/Controls";
import { GLOWS, LOOKS, hasGlow } from "../../../editor/inspectors/spotlight/spotlightModel";
import { CursorPanel } from "../../../editor/panels/cursor/CursorPanel";
import type { ClickFxSettings, SpotlightMode } from "../settings";
import type { TabProps } from "../SettingsPage";

const pct = (v: number) => `${Math.round(v)}%`;

type Share = "spotlight_dim" | "spotlight_radius" | "spotlight_feather";

const SHARES: { key: Share; label: string; min: number; max: number }[] = [
  { key: "spotlight_dim", label: "Darkness", min: 20, max: 90 },
  { key: "spotlight_radius", label: "Circle", min: 5, max: 30 },
  { key: "spotlight_feather", label: "Soft edge", min: 2, max: 25 },
];

export function CursorTab({ settings, set, paper }: TabProps & { paper: string }) {
  const fx = settings.clickfx;
  const setFx = (patch: Partial<ClickFxSettings>) => set({ clickfx: { ...fx, ...patch } });
  return (
    <>
      <CursorPanel
        settings={settings.cursor}
        clicks={fx}
        wallpaper={paper ? `url("${paper}")` : "none"}
        onChange={(cursor) => set({ cursor })}
        onClicks={(clickfx) => set({ clickfx })}
      />
      <Item>
        <h3>Spotlight</h3>
        <Shelf
          label="Spotlight look"
          many="looks"
          count={3}
          options={LOOKS.map((l) => ({
            ...l,
            art: (
              <i
                className={`e-card-pic e-beam beam-${l.value}`}
                style={{ color: rgbCss(fx.spotlight_tint) }}
              />
            ),
          }))}
          value={fx.spotlight_mode}
          onChange={(v) => setFx({ spotlight_mode: v as SpotlightMode })}
        />
        <SwitchRow
          label="Spotlight all the time"
          hint="Follows the cursor from start to end"
          on={fx.spotlight}
          onChange={(spotlight) => setFx({ spotlight })}
        />
        <Disclosure id="hud-spotlight">
          {hasGlow(fx.spotlight_mode) && (
            <Colors
              label="Glow"
              value={fx.spotlight_tint}
              options={GLOWS}
              onChange={(spotlight_tint) => setFx({ spotlight_tint })}
            />
          )}
          {SHARES.map(({ key, label, min, max }) => (
            <Slider
              key={key}
              min={min}
              max={max}
              step={1}
              value={Math.round(fx[key] * 100)}
              onChange={(v) => setFx({ [key]: v / 100 })}
              label={label}
              formatValue={pct}
            />
          ))}
        </Disclosure>
      </Item>
    </>
  );
}
