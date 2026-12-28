import { inPlaces, isPalette, PALETTES } from "../model/palettes";

// Ready colours in one click. Each lies in the places the effect has.
export const Palettes = ({
  tones,
  onPick,
}: {
  tones: readonly string[];
  onPick: (tones: string[]) => void;
}) => (
  <div className="e-palettes" role="group" aria-label="Ready colours">
    {PALETTES.map((p) => (
      <button
        key={p.name}
        type="button"
        title={p.name}
        aria-label={p.name}
        aria-pressed={isPalette(p, tones)}
        onClick={() => onPick(inPlaces(p, tones))}
      >
        {p.tones.map((t) => (
          <i key={t} style={{ background: t }} />
        ))}
      </button>
    ))}
  </div>
);
