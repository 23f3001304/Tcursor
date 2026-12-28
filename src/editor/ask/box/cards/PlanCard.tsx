import { Btn, SwitchRow } from "../../../controls/Controls";
import type { Plan } from "../../../director/plan/usePlan";
import { Glyph } from "../../../shell/glyphs/Glyph";
import { SketchCard } from "./SketchCard";

export function PlanCard({ plan }: { plan: Plan }) {
  return (
    <>
      <h3>{plan.note || "Here is what would change"}</h3>
      <SketchCard pages={plan.sketch} />
      <ul className="e-scroll">
        {plan.rows!.map((r) => (
          <li key={r.id} className={plan.skipped.has(r.id) ? "off" : undefined}>
            <button type="button" title="Show me" onClick={() => plan.look(r)}>
              <Glyph of={r.mark} size={20} />
            </button>
            <SwitchRow
              label={r.name}
              hint={r.more}
              on={!plan.skipped.has(r.id)}
              onChange={() => plan.flip(r.id)}
            />
          </li>
        ))}
      </ul>
    </>
  );
}

export function OfferActs({ plan }: { plan: Plan }) {
  const { phase, skipped } = plan;
  const rows = plan.rows!;
  return (
    <>
      <span>{rows.length > 1 ? `${rows.length} suggestions` : rows[0].name}</span>
      <Btn onClick={plan.drop}>Discard</Btn>
      <Btn
        kind="solid"
        disabled={phase === "keeping" || skipped.size === rows.length}
        onClick={() => void plan.keep()}
      >
        {rows.length > 1 && !skipped.size ? "Keep all" : "Keep"}
      </Btn>
    </>
  );
}
