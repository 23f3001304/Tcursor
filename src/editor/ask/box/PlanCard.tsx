import { SwitchRow } from "../../controls/Controls";
import type { Plan } from "../../director/plan/usePlan";
import { Glyph } from "../../shell/glyphs/Glyph";

export function PlanCard({ plan }: { plan: Plan }) {
  return (
    <>
      <h3>{plan.note || "Here is what would change"}</h3>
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
