import { useState } from "react";
import { Btn } from "../../controls/Controls";
import { MAX_PRESET_NAME } from "./layoutPresets";

export function LookName({
  initial,
  what = "look",
  check,
  onCommit,
  onCancel,
}: {
  initial: string;
  what?: string;
  check: (name: string) => string | null;
  onCommit: (name: string) => void;
  onCancel: () => void;
}) {
  const [name, setName] = useState(initial);
  const [error, setError] = useState<string | null>(null);
  const commit = () => {
    const problem = check(name);
    if (problem) setError(problem);
    else onCommit(name.trim());
  };
  return (
    <div className="e-group">
      <input
        className="e-input"
        value={name}
        autoFocus
        maxLength={MAX_PRESET_NAME + 1}
        aria-label={`Name for this ${what}`}
        aria-invalid={error !== null || undefined}
        placeholder={`Name this ${what}`}
        onChange={(e) => {
          setName(e.target.value);
          setError(null);
        }}
        onKeyDown={(e) => {
          e.stopPropagation();
          if (e.key === "Enter") commit();
          if (e.key === "Escape") onCancel();
        }}
      />
      {error && (
        <p className="e-err" role="alert">
          {error}
        </p>
      )}
      <div className="e-pair">
        <Btn kind="soft" onClick={onCancel}>
          Cancel
        </Btn>
        <Btn kind="soft" onClick={commit}>
          Save
        </Btn>
      </div>
    </div>
  );
}
