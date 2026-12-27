import type { Art } from "../../../../shared/art/types";
import { FIRST_TONES, hexOf, MORE_TONES } from "../../../../shared/art/read/tones";
import { fromHex, toHex } from "../../../controls/Controls";
import { LiveColour } from "../../look/fields/LiveColour";

const NAMED = [...FIRST_TONES, ...MORE_TONES];
const USUAL = ["accent", "second", "ink"];

// The colour of one part. One of the graphic's own colours is kept by its name, so it follows the style.
export function ToneField({
  art,
  label,
  tone,
  usual,
  choices = USUAL,
  onChange,
}: {
  art: Art;
  label: string;
  tone: string | null;
  usual: string;
  choices?: readonly string[];
  onChange: (tone: string) => unknown;
}) {
  const tones = NAMED.flatMap(({ key, label: name }) => {
    const hex = hexOf(art, key);
    return hex ? { key, name, hex } : [];
  });
  const few = tones.filter((t) => choices.includes(t.key));
  return (
    <LiveColour
      label={label}
      value={(tone && hexOf(art, tone)) ?? hexOf(art, usual) ?? "#ffffff"}
      options={few.map((t) => ({ name: t.name, rgb: fromHex(t.hex) }))}
      onChange={(hex) => onChange(few.find((t) => toHex(fromHex(t.hex)) === hex)?.key ?? hex)}
    />
  );
}
