import { STYLES, type GraphicStyle } from "../../../../shared/art/ready";
import { hexOf } from "../../../../shared/art/read/tones";
import { Cards } from "../../../controls/Controls";

const COLS = 5;
const BARS = ["accent", "second", "third"];

// A small sheet in the colours of a style.
const Sheet = ({ of }: { of: GraphicStyle }) => {
  const tone = (name: string) => hexOf({ style: of.key }, name) ?? undefined;
  return (
    <span className="e-sheet" style={{ background: tone("ground") }} aria-hidden>
      <em style={{ background: tone("ink") }} />
      {BARS.map((name) => (
        <i key={name} style={{ background: tone(name) }} />
      ))}
    </span>
  );
};

export const StyleRow = ({
  value,
  onChange,
  label = "Style",
}: {
  value: string;
  onChange: (key: string) => void;
  label?: string;
}) => (
  <Cards
    label={label}
    cols={COLS}
    value={value}
    options={STYLES.map((s) => ({ value: s.key, label: s.name, title: s.say, art: <Sheet of={s} /> }))}
    onChange={onChange}
  />
);
