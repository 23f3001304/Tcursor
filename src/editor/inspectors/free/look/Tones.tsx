import { useEffect, useRef, useState } from "react";
import { IconMinus, IconPlus } from "@tabler/icons-react";
import { Btn } from "../../../controls/Controls";
import { debounce } from "../../../util/debounce";

const PAUSE_MS = 350;
const USUAL = ["#fbfaf7", "#ffb340", "#ff5b3d", "#2f7bff", "#0e1a2f"];

export const nextTone = (tones: readonly string[]): string =>
  USUAL.find((c) => !tones.includes(c)) ?? USUAL[0];

// The colour window of Windows sends every step of a drag, so only the colour it stops at is kept.
function Dot({ label, value, onChange }: { label: string; value: string; onChange: (v: string) => unknown }) {
  const [draft, setDraft] = useState<string | null>(null);
  const latest = useRef(onChange);
  latest.current = onChange;
  const [send] = useState(() => debounce((v: string) => void latest.current(v), PAUSE_MS));
  useEffect(() => () => send.flush(), [send]);
  useEffect(() => setDraft(null), [value]);
  const shown = draft ?? value;
  return (
    <label className="e-dot any" title={shown} style={{ background: shown }}>
      <input
        type="color"
        aria-label={label}
        value={shown}
        onChange={(e) => {
          setDraft(e.target.value);
          send(e.target.value);
        }}
      />
    </label>
  );
}

// A run of colours: one to four, or none where the letters' own are used.
export function Tones({
  label,
  tones,
  least = 0,
  most,
  none = "As the letters",
  first,
  onChange,
}: {
  label: string;
  tones: readonly string[];
  least?: number;
  most: number;
  none?: string;
  first?: string;
  onChange: (tones: string[]) => unknown;
}) {
  return (
    <div className="e-colors e-tones" data-name={label}>
      <span>{label}</span>
      <div role="group" aria-label={label}>
        {!tones.length && <em>{none}</em>}
        {tones.map((t, i) => (
          <Dot
            key={i}
            label={tones.length > 1 ? `${label}: colour ${i + 1}` : `${label}: colour`}
            value={t}
            onChange={(v) => onChange(tones.map((o, k) => (k === i ? v : o)))}
          />
        ))}
        <span>
          <Btn
            label={`${label}: one less`}
            disabled={tones.length <= least}
            icon={<IconMinus size={14} stroke={2.2} />}
            onClick={() => void onChange(tones.slice(0, -1))}
          />
          <Btn
            label={`${label}: one more`}
            disabled={tones.length >= most}
            icon={<IconPlus size={14} stroke={2.2} />}
            onClick={() => void onChange([...tones, (!tones.length && first) || nextTone(tones)])}
          />
        </span>
      </div>
    </div>
  );
}

export const OneTone = ({
  label,
  tone,
  first,
  none,
  onChange,
}: {
  label: string;
  tone: string | null;
  first?: string;
  none?: string;
  onChange: (tone: string | null) => unknown;
}) => (
  <Tones
    label={label}
    tones={tone ? [tone] : []}
    most={1}
    none={none}
    first={first}
    onChange={(t) => onChange(t[0] ?? null)}
  />
);
