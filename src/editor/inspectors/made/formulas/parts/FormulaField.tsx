import { useEffect, useState } from "react";
import { IconX } from "@tabler/icons-react";
import { MAX_LONG } from "../../../../../shared/made/made";
import { inLines, inOneLine } from "../model/body";
import type { Key } from "../model/keys";

export function FormulaField({
  of,
  value,
  why,
  onEdit,
  onDrop,
}: {
  of: Omit<Key, "key"> & { key: string };
  value: string;
  why: string;
  onEdit: (text: string) => void;
  onDrop: () => void;
}) {
  const own = of.key === "with";
  const [typed, setTyped] = useState<string | null>(null);
  useEffect(() => setTyped((t) => (t !== null && inOneLine(t) === value ? t : null)), [value]);
  return (
    <div className="e-formula-field">
      <div>
        <strong>{of.label}</strong>
        <small title={of.says}>{of.says}</small>
        <button type="button" aria-label={`Remove ${of.label}`} title="Remove" onClick={onDrop}>
          <IconX size={13} stroke={2} />
        </button>
      </div>
      <textarea
        className={why ? "e-input e-formula wrong" : "e-input e-formula"}
        aria-label={`Formula: ${of.label}`}
        aria-invalid={!!why || undefined}
        rows={1}
        maxLength={MAX_LONG}
        spellCheck={false}
        value={typed ?? (own ? inLines(value) : value)}
        onChange={(e) => {
          setTyped(e.target.value);
          onEdit(inOneLine(e.target.value));
        }}
        onKeyDown={(e) => e.stopPropagation()}
        onBlur={() => setTyped(null)}
      />
      {why && (
        <p className="e-err" role="alert">
          {why}
        </p>
      )}
    </div>
  );
}
