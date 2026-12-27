import { IconPlus, IconX } from "@tabler/icons-react";

// One button for each of several, with a way to take it out and to add one more.
export function Sets({
  label,
  names,
  at,
  most,
  more,
  onPick,
  onDrop,
  onAdd,
}: {
  label: string;
  names: readonly string[];
  at: number;
  most: number;
  more: string;
  onPick: (at: number) => void;
  onDrop: (at: number) => unknown;
  onAdd: () => unknown;
}) {
  if (!names.length) return null;
  return (
    <div className="e-ons" role="group" aria-label={label}>
      {names.map((name, i) => (
        <div key={i} className={i === at ? "on" : undefined}>
          <button type="button" aria-pressed={i === at} onClick={() => onPick(i)}>
            {name}
          </button>
          <button
            type="button"
            aria-label={`Remove ${name.toLowerCase()}`}
            title="Remove"
            className="off"
            onClick={() => void onDrop(i)}
          >
            <IconX size={13} stroke={2} />
          </button>
        </div>
      ))}
      {names.length < most && (
        <button
          type="button"
          className="add"
          aria-label="Add a set"
          title={more}
          onClick={() => void onAdd()}
        >
          <IconPlus size={14} stroke={2.2} />
        </button>
      )}
    </div>
  );
}
