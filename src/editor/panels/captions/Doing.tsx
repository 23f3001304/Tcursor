export function Doing({ label, pct }: { label: string; pct: number }) {
  const done = Math.max(0, Math.min(100, Math.round(pct)));
  return (
    <div
      className="e-doing"
      role="progressbar"
      aria-label={label}
      aria-valuemin={0}
      aria-valuemax={100}
      aria-valuenow={done}
    >
      <i style={{ width: `${done}%` }} />
      <span>{label}</span>
      <span>{done}%</span>
    </div>
  );
}
