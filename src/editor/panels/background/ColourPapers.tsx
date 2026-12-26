import { IconColorPicker } from "@tabler/icons-react";
import type { BackgroundSettings } from "../../../hud/settings/settings";
import { Cards, fromHex, rgbCss, toHex } from "../../controls/Controls";
import { COLOURS } from "./backgroundPresets";

export function ColourPapers({
  bg,
  setBg,
}: {
  bg: BackgroundSettings;
  setBg: (patch: Partial<BackgroundSettings>) => void;
}) {
  const solid = bg.kind === "solid";
  const known = COLOURS.find((c) => solid && rgbCss(c.rgb) === rgbCss(bg.solid))?.name ?? null;
  const own = solid && known === null;
  return (
    <Cards
      label="Colour"
      bare
      options={COLOURS.map((c) => ({
        value: c.name,
        label: c.name,
        art: <span className="e-card-pic" style={{ background: rgbCss(c.rgb) }} />,
      }))}
      value={known}
      onChange={(name) => setBg({ kind: "solid", solid: COLOURS.find((c) => c.name === name)!.rgb })}
      tail={
        <label className="e-card-any" title="Any colour">
          <span className="e-card-art">
            {own ? (
              <span className="e-card-pic" style={{ background: rgbCss(bg.solid) }} />
            ) : (
              <span className="e-card-own">
                <IconColorPicker size={18} stroke={1.7} />
                Your own
              </span>
            )}
            {own && <b />}
          </span>
          <input
            type="color"
            aria-label="Your own colour"
            value={toHex(bg.solid)}
            onChange={(e) => setBg({ kind: "solid", solid: fromHex(e.target.value) })}
          />
        </label>
      }
    />
  );
}
