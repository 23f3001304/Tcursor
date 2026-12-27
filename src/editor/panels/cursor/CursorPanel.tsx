import type { ReactNode } from "react";
import type { ClickFxSettings, CursorSettings, CursorStyle } from "../../../hud/settings/settings";
import { Btn, Disclosure, Item, Presets, Segmented, Shelf, Slider, SwitchRow } from "../../controls/Controls";
import { ClickShelf, ClickTuning, HeldEffect } from "./ClickFields";
import { DEFAULT_CURSOR_SETTINGS, FEELS, bounceOf, feelOf, withBounce, type Feel } from "./cursorFeel";
import { PackFace } from "./PackFace";
import { packCategories } from "./packCategories";
import { TryCursor } from "./TryCursor";
import { spriteOf, usePacks } from "./usePacks";

const STYLES: { value: CursorStyle; label: string; title: string }[] = [
  { value: "system", label: "Original", title: "The cursor as it was recorded" },
  { value: "enhanced", label: "Enhanced", title: "Redrawn, so you can restyle and smooth it" },
  { value: "hidden", label: "Hidden", title: "No cursor in the video" },
];

const FEEL_OPTIONS: { value: Feel; label: string; title: string }[] = [
  { value: "natural", label: "Natural", title: "Moves exactly as you moved" },
  { value: "smooth", label: "Smooth", title: "Takes the shake out" },
  { value: "cinematic", label: "Cinematic", title: "Long, straight glides" },
];

const pct = (v: number) => `${Math.round(v)}%`;

export function CursorPanel({
  settings,
  clicks,
  wallpaper,
  onChange,
  onClicks,
  recordedWithoutCursor = false,
  clickLook,
}: {
  settings: CursorSettings;
  clicks: ClickFxSettings;
  wallpaper: string;
  onChange: (v: CursorSettings) => void;
  onClicks: (v: ClickFxSettings) => void;
  recordedWithoutCursor?: boolean;
  clickLook?: ReactNode;
}) {
  const set = (patch: Partial<CursorSettings>) => onChange({ ...settings, ...patch });
  const setClicks = (patch: Partial<ClickFxSettings>) => onClicks({ ...clicks, ...patch });
  const own = usePacks((pack) => set({ pack }));
  const drawn = settings.style === "enhanced";
  const packs = packCategories(own.packs).flatMap((c) =>
    c.packs.map((p) => ({ value: p.id, label: p.name, group: c.name, art: <PackFace src={spriteOf(p)} /> })),
  );
  const share = (key: "smoothness" | "path_idealize" | "motion_blur" | "tilt", label: string) => (
    <Slider
      min={0}
      max={100}
      step={5}
      value={Math.round(settings[key] * 100)}
      onChange={(v) => set({ [key]: v / 100 })}
      label={label}
      formatValue={pct}
    />
  );
  return (
    <>
      <Item>
        <TryCursor
          cursor={settings}
          clicks={clicks}
          sprite={spriteOf(own.packs.find((p) => p.id === settings.pack))}
          wallpaper={wallpaper}
        />
        <Segmented
          value={settings.style}
          options={STYLES}
          onChange={(style) => set({ style })}
          ariaLabel="Cursor style"
        />
        {settings.style === "system" && recordedWithoutCursor && (
          <p>Drawn again from the path you moved, because this recording has no cursor in the picture.</p>
        )}
      </Item>
      {drawn && (
        <Item>
          {packs.length > 0 && (
            <Shelf
              label="Cursor look"
              many="cursors"
              cols={4}
              count={4}
              options={packs}
              value={settings.pack}
              onChange={(pack) => set({ pack })}
            />
          )}
          <Slider
            min={40}
            max={300}
            step={10}
            value={Math.round(settings.size * 100)}
            onChange={(v) => set({ size: v / 100 })}
            label="Size"
            formatValue={pct}
          />
        </Item>
      )}
      {drawn && (
        <Item>
          <h3>Movement</h3>
          <Presets
            value={feelOf(settings)}
            options={FEEL_OPTIONS}
            onPick={(f) => set(FEELS[f])}
            ariaLabel="Movement"
          />
        </Item>
      )}
      <Item>
        <h3>When you click</h3>
        <ClickShelf clicks={clicks} set={setClicks} />
        {clickLook}
      </Item>
      <Item>
        <Disclosure id="cursor">
          <SwitchRow
            label="Show the keys I press"
            on={clicks.captions}
            onChange={(captions) => setClicks({ captions })}
          />
          <ClickTuning clicks={clicks} set={setClicks} />
          <HeldEffect clicks={clicks} set={setClicks} />
          {drawn && (
            <>
              <Slider
                min={0}
                max={100}
                step={5}
                value={Math.round(bounceOf(settings) * 100)}
                onChange={(v) => onChange(withBounce(settings, v / 100))}
                label="Click bounce"
                formatValue={(v) => (v > 0 ? pct(v) : "Off")}
              />
              {share("smoothness", "Smoothness")}
              {share("path_idealize", "Straighter path")}
              {share("motion_blur", "Trail")}
              {share("tilt", "Lean")}
              <SwitchRow
                label="Glass behind it"
                on={settings.back === "glass"}
                onChange={(v) => set({ back: v ? "glass" : "none" })}
              />
              <h3>Your own cursors</h3>
              <p>
                A folder with one picture for each cursor. Start from the ready-made one and swap the
                pictures.
              </p>
              <Btn kind="soft" disabled={own.busy} onClick={() => void own.add()}>
                Add a folder
              </Btn>
              <Btn kind="soft" disabled={own.busy} onClick={() => void own.starter()}>
                Make a starter folder
              </Btn>
              {own.error && (
                <p className="e-err" role="alert">
                  {own.error}
                </p>
              )}
            </>
          )}
          <Btn kind="soft" onClick={() => onChange(DEFAULT_CURSOR_SETTINGS)}>
            Reset cursor
          </Btn>
        </Disclosure>
      </Item>
    </>
  );
}
