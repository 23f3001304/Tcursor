import { useState } from "react";
import { IconUserFilled } from "@tabler/icons-react";
import { Btn, Cards, Disclosure, Item, Segmented, Slider } from "../../../editor/controls/Controls";
import { LayoutCards } from "../../../editor/inspectors/layout/LayoutCards";
import { CameraRing, CameraTuning } from "../../../editor/panels/camera/CameraTuning";
import { resetLayout } from "../../../editor/panels/layout/layoutPresets";
import {
  CORNERS,
  MODE_HAS_CORNER,
  MODE_HAS_SHAPE,
  MODE_SLIDERS,
  SHAPES,
  SLIDERS,
  pct,
  type Knob,
  type ModeKey,
} from "../../preferences/appearanceFields";
import { Frame } from "../../preview/Frame";
import type { ModeAppearance } from "../settings";
import type { TabProps } from "../SettingsPage";

const PLACES = CORNERS.map(([value]) => ({
  value,
  label: value.replace("_", " ").replace(/^./, (c) => c.toUpperCase()),
  art: <i className={`e-corner c-${value}`} />,
}));
const FORMS = SHAPES.map(([value, label]) => ({ value, label: value === "rect" ? "Square" : label }));
const MAIN: Partial<Record<Knob, string>> = {
  screen_size: "Screen size",
  cam_size: "Camera size",
  pad: "Padding",
  screen_radius: "Corners",
};

export function LayoutTab({ settings, set, paper }: TabProps & { paper: string }) {
  const [mode, setMode] = useState<ModeKey>("screen");
  const app = settings.appearance;
  const ma = app[mode];
  const change = (patch: Partial<ModeAppearance>) =>
    set({ appearance: { ...app, [mode]: { ...ma, ...patch } } });
  const knob = (k: Knob, label: string) => (
    <Slider
      key={k}
      min={SLIDERS[k].min}
      max={SLIDERS[k].max}
      step={SLIDERS[k].step}
      value={ma[k]}
      onChange={(v) => change({ [k]: v })}
      label={label}
      formatValue={k === "screen_radius" ? (v) => String(Math.round(v * 1000)) : pct}
    />
  );
  return (
    <>
      <Item>
        <Frame
          mode={mode}
          ma={ma}
          paper={paper}
          picture={null}
          cam={
            <span className="h-sitter">
              <IconUserFilled aria-hidden />
            </span>
          }
        />
        <LayoutCards value={mode} presets={null} onChange={setMode} />
      </Item>
      <Item>
        <h3>Sizes</h3>
        {(Object.keys(MAIN) as Knob[])
          .filter((k) => MODE_SLIDERS[mode].includes(k))
          .map((k) => knob(k, MAIN[k]!))}
      </Item>
      {MODE_HAS_SHAPE[mode] && (
        <Item>
          <h3>Camera</h3>
          {MODE_HAS_CORNER[mode] && (
            <Cards
              label="Corner"
              bare
              cols={4}
              options={PLACES}
              value={ma.cam_corner}
              onChange={(cam_corner) => change({ cam_corner })}
            />
          )}
          <Segmented
            value={ma.cam_shape}
            options={FORMS}
            onChange={(cam_shape) => change({ cam_shape })}
            ariaLabel="Shape"
          />
          {ma.cam_shape === "rounded" && knob("cam_radius", "Roundness")}
          <CameraRing ma={ma} set={change} />
        </Item>
      )}
      <Item>
        <Disclosure id="hud-layout">
          {MODE_HAS_SHAPE[mode] && (
            <CameraTuning
              mode={mode}
              ma={ma}
              set={change}
              zoom={settings.zoom}
              setZoom={(patch) => set({ zoom: { ...settings.zoom, ...patch } })}
            />
          )}
          <Btn kind="soft" onClick={() => set({ appearance: resetLayout(app, mode) })}>
            Reset this layout
          </Btn>
        </Disclosure>
      </Item>
    </>
  );
}
