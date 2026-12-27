import { useEffect, useRef, useState } from "react";
import { debounce } from "../../../util/debounce";

const TYPING_MS = 160;

export function Words({
  name,
  value,
  rows = 1,
  placeholder,
  max,
  onChange,
}: {
  name: string;
  value: string;
  rows?: number;
  placeholder?: string;
  max?: number;
  onChange: (text: string) => Promise<unknown>;
}) {
  const [draft, setDraft] = useState<string | null>(null);
  const latest = useRef(onChange);
  latest.current = onChange;
  const sent = useRef<string | null>(null);
  const save = (text: string) => {
    sent.current = text;
    return latest.current(text);
  };
  const [send] = useState(() => debounce(save, TYPING_MS));
  useEffect(() => () => send.flush(), [send]);
  const leave = () => {
    send.cancel();
    if (draft === null) return;
    const saved = draft === (sent.current ?? value) ? Promise.resolve() : save(draft);
    sent.current = null;
    void saved.then(() => setDraft(null));
  };
  return (
    <textarea
      className="e-input"
      data-name={name}
      aria-label={name}
      rows={rows}
      placeholder={placeholder}
      maxLength={max}
      spellCheck
      value={draft ?? value}
      onChange={(e) => {
        setDraft(e.target.value);
        send(e.target.value);
      }}
      onKeyDown={(e) => e.stopPropagation()}
      onBlur={leave}
    />
  );
}
