import { IconSearch, IconX } from "@tabler/icons-react";

export const Find = ({
  value,
  onChange,
  among,
  label = "Find an effect",
}: {
  value: string;
  onChange: (v: string) => void;
  among: number;
  label?: string;
}) => (
  <div className="e-find">
    <IconSearch size={15} stroke={2} aria-hidden />
    <input
      className="e-input"
      aria-label={label}
      placeholder={`Find in ${among}`}
      value={value}
      autoComplete="off"
      spellCheck={false}
      onChange={(e) => onChange(e.target.value)}
      onKeyDown={(e) => {
        e.stopPropagation();
        if (e.key === "Escape") onChange("");
      }}
    />
    {value && (
      <button type="button" aria-label="Clear" title="Clear" onClick={() => onChange("")}>
        <IconX size={14} stroke={2} />
      </button>
    )}
  </div>
);
