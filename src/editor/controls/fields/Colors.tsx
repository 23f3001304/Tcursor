import { IconColorPicker } from "@tabler/icons-react";
import { fromHex, toHex } from "./ColorInput";

export type Rgb = [number, number, number];

export const rgbCss = (c: Rgb) => `rgb(${c[0]}, ${c[1]}, ${c[2]})`;

export interface NamedColor {
  name: string;
  rgb: Rgb;
}

export function Colors({
  label,
  value,
  options,
  onChange,
  disabled = false,
}: {
  label: string;
  value: Rgb;
  options: readonly NamedColor[];
  onChange: (c: Rgb) => void;
  disabled?: boolean;
}) {
  const known = options.some((o) => rgbCss(o.rgb) === rgbCss(value));
  return (
    <div className={disabled ? "e-colors off" : "e-colors"} data-name={label}>
      <span>{label}</span>
      <div role="radiogroup" aria-label={label}>
        {options.map((o) => (
          <button
            key={o.name}
            type="button"
            role="radio"
            className="e-dot"
            aria-label={o.name}
            title={o.name}
            aria-checked={rgbCss(o.rgb) === rgbCss(value)}
            disabled={disabled}
            style={{ background: rgbCss(o.rgb) }}
            onClick={() => onChange(o.rgb)}
          />
        ))}
        <label
          className={known ? "e-dot any" : "e-dot any on"}
          title="Any colour"
          style={known ? undefined : { background: rgbCss(value) }}
        >
          {known && <IconColorPicker size={14} stroke={1.8} />}
          <input
            type="color"
            aria-label={`${label}: any colour`}
            disabled={disabled}
            value={toHex(value)}
            onChange={(e) => onChange(fromHex(e.target.value))}
          />
        </label>
      </div>
    </div>
  );
}
