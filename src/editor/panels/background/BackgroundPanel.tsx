import type { ReactNode } from "react";
import type { EditDoc } from "../../../shared/edit";
import type { BackgroundSettings } from "../../../hud/settings/settings";
import { Btn, Cards, Disclosure, Item, Slider } from "../../controls/Controls";
import { DEFAULT_BG, FRAMES, frameOf, withFrame } from "./backgroundPresets";
import { Papers } from "./Papers";

const pct = (v: number) => `${Math.round(v)}%`;
const PAD_MAX = 25;

export function BackgroundPanel({
  folder,
  doc,
  wallpaper,
  waves,
  onSaveSettings,
}: {
  folder: string;
  doc: EditDoc;
  wallpaper: string;
  waves?: ReactNode;
  onSaveSettings: (next: EditDoc["settings"]) => void;
}) {
  const { appearance: app, background: bg } = doc.settings;
  const save = (patch: Partial<EditDoc["settings"]>) => onSaveSettings({ ...doc.settings, ...patch });
  const setBg = (patch: Partial<BackgroundSettings>) => save({ background: { ...bg, ...patch } });
  const frame = (pad: number, radius: number) => save({ appearance: withFrame(app, pad, radius) });
  const { pad, screen_radius: radius } = app.screen;
  return (
    <>
      <Item>
        <Papers folder={folder} bg={bg} setBg={setBg} />
        {waves}
      </Item>
      <Item>
        <h3>Frame</h3>
        <Cards
          label="Frame"
          cols={4}
          options={FRAMES.map((f) => ({
            value: f.id,
            label: f.label,
            art: (
              <span className="e-card-pic" style={{ backgroundImage: wallpaper }}>
                <i
                  className="e-frame-win"
                  style={{ inset: `${f.pad * 88}% ${f.pad * 88}%`, borderRadius: f.radius * 230 }}
                />
              </span>
            ),
          }))}
          value={frameOf(app.screen)}
          onChange={(id) => {
            const f = FRAMES.find((x) => x.id === id)!;
            frame(f.pad, f.radius);
          }}
        />
      </Item>
      <Item>
        <Disclosure id="background">
          <Slider
            min={0}
            max={PAD_MAX}
            step={1}
            value={Math.round(pad * 100)}
            onChange={(v) => frame(v / 100, radius)}
            label="Padding"
            formatValue={pct}
          />
          <Slider
            min={0}
            max={80}
            step={1}
            value={Math.round(radius * 1000)}
            onChange={(v) => frame(pad, v / 1000)}
            label="Corners"
            formatValue={(v) => String(Math.round(v))}
          />
          {bg.kind !== "video" && (
            <Slider
              min={0}
              max={100}
              step={5}
              value={Math.round(bg.blur * 100)}
              onChange={(v) => setBg({ blur: v / 100 })}
              label="Blur"
              formatValue={pct}
            />
          )}
          <Slider
            min={0}
            max={80}
            step={1}
            value={Math.round(bg.dim * 100)}
            onChange={(v) => setBg({ dim: v / 100 })}
            label="Dim"
            formatValue={pct}
          />
          <Btn
            kind="soft"
            onClick={() =>
              save({
                background: { ...DEFAULT_BG, asset: bg.asset },
                appearance: withFrame(app, FRAMES[1].pad, FRAMES[1].radius),
              })
            }
          >
            Reset background
          </Btn>
        </Disclosure>
      </Item>
    </>
  );
}
