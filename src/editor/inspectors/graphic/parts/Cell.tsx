import { useEffect, useRef, useState } from "react";
import { debounce } from "../../../util/debounce";

const TYPING_MS = 220;

// One field of a table. What is typed is kept while it is typed, and a number only once it is one.
export function Cell({
  label,
  value,
  placeholder,
  number = false,
  max,
  onChange,
}: {
  label: string;
  value: string;
  placeholder?: string;
  number?: boolean;
  max?: number;
  onChange: (text: string) => unknown;
}) {
  const [draft, setDraft] = useState<string | null>(null);
  const latest = useRef({ onChange, value });
  latest.current = { onChange, value };
  const [send] = useState(() =>
    debounce((text: string) => {
      const said = number ? text.trim().replace(/,/g, "") : text;
      if (number && (said === "" || !Number.isFinite(Number(said)))) return;
      if (said !== latest.current.value) void latest.current.onChange(said);
    }, TYPING_MS),
  );
  useEffect(() => () => send.flush(), [send]);
  return (
    <input
      className={number ? "e-input e-cell number" : "e-input e-cell"}
      aria-label={label}
      title={label}
      inputMode={number ? "decimal" : undefined}
      placeholder={placeholder}
      maxLength={max}
      autoComplete="off"
      spellCheck={!number}
      value={draft ?? value}
      onChange={(e) => {
        setDraft(e.target.value);
        send(e.target.value);
      }}
      onKeyDown={(e) => {
        e.stopPropagation();
        if (e.key === "Enter") e.currentTarget.blur();
      }}
      onBlur={() => {
        send.flush();
        setDraft(null);
      }}
    />
  );
}
