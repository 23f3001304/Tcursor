import { useEffect, useRef, useState } from "react";
import { IconSearch } from "@tabler/icons-react";
import type { Sign } from "../../../../shared/ipc/graphics";
import { debounce } from "../../../util/debounce";
import { findSigns, useSign } from "./signs";

const TYPING_MS = 200;
const FIRST = "star";

export function SignArt({ of, size }: { of: Sign | null; size: number }) {
  const solid = !!of?.name.endsWith("-filled");
  return (
    <svg
      width={size}
      height={size}
      viewBox="0 0 24 24"
      fill={solid ? "currentColor" : "none"}
      stroke={solid ? "none" : "currentColor"}
      strokeWidth="2"
      strokeLinecap="round"
      strokeLinejoin="round"
      aria-hidden
    >
      {of?.lines.map((d, i) => (
        <path key={i} d={d} />
      ))}
    </svg>
  );
}

// The button that shows the icon, for a row that opens the search below it.
export function SignButton({
  label,
  name,
  open,
  onOpen,
}: {
  label: string;
  name: string;
  open: boolean;
  onOpen: () => void;
}) {
  const sign = useSign(name);
  return (
    <button
      type="button"
      className="e-sign"
      aria-label={label}
      title={label}
      aria-expanded={open}
      onClick={onOpen}
    >
      <SignArt of={sign} size={18} />
    </button>
  );
}

export function SignPick({ value, onPick }: { value: string; onPick: (name: string) => void }) {
  const [query, setQuery] = useState("");
  const [found, setFound] = useState<readonly Sign[] | null>(null);
  const turn = useRef(0);
  const [find] = useState(() => {
    const look = (words: string) => {
      const mine = ++turn.current;
      void findSigns(words).then((got) => mine === turn.current && setFound(got));
    };
    return { now: look, soon: debounce(look, TYPING_MS) };
  });
  useEffect(() => {
    find.now(value || FIRST);
    return () => find.soon.cancel();
  }, [find]); // eslint-disable-line react-hooks/exhaustive-deps
  return (
    <div className="e-signs">
      <div className="e-find">
        <IconSearch size={15} stroke={2} aria-hidden />
        <input
          className="e-input"
          aria-label="Find an icon"
          placeholder="Find an icon: rocket, heart, mail"
          value={query}
          autoComplete="off"
          spellCheck={false}
          onChange={(e) => {
            setQuery(e.target.value);
            find.soon(e.target.value.trim() || value || FIRST);
          }}
          onKeyDown={(e) => e.stopPropagation()}
        />
      </div>
      {found?.length === 0 && <p>No icon by that name.</p>}
      <div role="radiogroup" aria-label="Icons">
        {found?.map((s) => (
          <button
            key={s.name}
            type="button"
            role="radio"
            aria-checked={s.name === value}
            aria-label={s.name.replace(/-/g, " ")}
            title={s.name.replace(/-/g, " ")}
            onClick={() => onPick(s.name)}
          >
            <SignArt of={s} size={20} />
          </button>
        ))}
      </div>
    </div>
  );
}
