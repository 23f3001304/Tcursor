import { useEffect, useRef, useState } from "react";
import { Colors, fromHex, toHex, type NamedColor, type Rgb } from "../../../controls/Controls";
import { debounce } from "../../../util/debounce";

const PAUSE_MS = 350;
const USUAL: NamedColor[] = [
  { name: "Coral", rgb: [255, 91, 61] },
  { name: "Amber", rgb: [255, 179, 64] },
  { name: "Blue", rgb: [47, 123, 255] },
  { name: "White", rgb: [251, 250, 247] },
];
const SHOWN = 3;

const same = (a: Rgb, b: Rgb) => toHex(a) === toHex(b);

export function coloursFor(first: Rgb): NamedColor[] {
  const rest = USUAL.filter((c) => !same(c.rgb, first));
  const own = USUAL.find((c) => same(c.rgb, first)) ?? { name: "As it came", rgb: first };
  return [own, ...rest].slice(0, SHOWN);
}

// The colour window of Windows sends every step of a drag. Only the colour the person stops at is kept,
// so one drag is one step back.
export function LiveColour({
  label,
  value,
  first = value,
  options = coloursFor(fromHex(first)),
  onChange,
}: {
  label: string;
  value: string;
  // The colour it came with, which stands first among the usual ones.
  first?: string;
  options?: readonly NamedColor[];
  onChange: (hex: string) => unknown;
}) {
  const [draft, setDraft] = useState<Rgb | null>(null);
  const latest = useRef(onChange);
  latest.current = onChange;
  const [send] = useState(() => debounce((c: Rgb) => void latest.current(toHex(c)), PAUSE_MS));
  useEffect(() => () => send.flush(), [send]);
  useEffect(() => setDraft(null), [value]);
  const change = (c: Rgb) => {
    setDraft(c);
    if (!options.some((o) => same(o.rgb, c))) return send(c);
    send.cancel();
    latest.current(toHex(c));
  };
  return <Colors label={label} value={draft ?? fromHex(value)} options={options} onChange={change} />;
}
