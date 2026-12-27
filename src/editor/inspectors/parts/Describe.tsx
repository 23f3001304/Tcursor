import { useState, type KeyboardEvent } from "react";
import { IconArrowUp, IconSparkles } from "@tabler/icons-react";
import { Btn } from "../../controls/Controls";
import type { Plan } from "../../director/plan/usePlan";

export type Asker = Pick<Plan, "phase" | "ask" | "stop">;

// `asks` makes the wish of what was typed, for where nothing is picked that it could be about.
export function Describe({
  plan,
  label,
  placeholder,
  asks = (said) => said,
}: {
  plan: Asker;
  label: string;
  placeholder: string;
  asks?: (said: string) => string;
}) {
  const [said, setSaid] = useState("");
  const busy = plan.phase === "asking" || plan.phase === "stopping";
  const text = said.trim();
  const go = () => {
    if (!text || busy) return;
    void plan.ask(asks(text));
  };
  const keys = (e: KeyboardEvent) => {
    e.stopPropagation();
    if (e.key === "Enter") go();
    if (e.key === "Escape") setSaid("");
  };
  return (
    <div className={busy ? "e-describe busy" : "e-describe"}>
      <IconSparkles size={16} stroke={1.8} aria-hidden />
      <input
        className="e-input"
        aria-label={label}
        placeholder={placeholder}
        value={said}
        disabled={busy}
        autoComplete="off"
        onChange={(e) => setSaid(e.target.value)}
        onKeyDown={keys}
      />
      {busy ? (
        <Btn disabled={plan.phase === "stopping"} onClick={plan.stop}>
          Stop
        </Btn>
      ) : (
        <Btn
          kind={text ? "solid" : ""}
          label="Ask for it"
          disabled={!text}
          icon={<IconArrowUp size={16} stroke={2.4} />}
          onClick={go}
        />
      )}
    </div>
  );
}
