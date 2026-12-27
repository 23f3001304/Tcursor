import { useEffect, useState } from "react";
import { MAX_NAME } from "../../../../shared/made/made";

export function EffectName({ name, onName }: { name: string; onName: (name: string) => unknown }) {
  const [draft, setDraft] = useState<string | null>(null);
  useEffect(() => setDraft(null), [name]);
  const leave = () => {
    const said = draft?.trim();
    setDraft(null);
    if (said && said !== name) void onName(said);
  };
  return (
    <input
      className="e-effect-name"
      aria-label="Name of this effect"
      title="Click to rename"
      maxLength={MAX_NAME}
      spellCheck={false}
      autoComplete="off"
      value={draft ?? name}
      onChange={(e) => setDraft(e.target.value)}
      onBlur={leave}
      onKeyDown={(e) => {
        e.stopPropagation();
        if (e.key === "Enter") e.currentTarget.blur();
        if (e.key === "Escape") setDraft(null);
      }}
    />
  );
}
