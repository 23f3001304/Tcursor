import { useEffect, useRef, useState, type ReactNode } from "react";
import type { AiWay } from "../../../../shared/ipc/director";
import { Picker, Segmented, SwitchRow } from "../../../controls/Controls";
import { chooseAi, setAiKey, useAiStatus } from "../../../director/way/aiWay";
import { CopyText } from "../../../director/way/CopyText";
import { KeyField } from "./KeyField";

const WAYS: { value: AiWay; label: string }[] = [
  { value: "key", label: "Claude, with a key" },
  { value: "own", label: "Your own Claude" },
  { value: "local", label: "This computer" },
];
const CLI: { value: AiWay; label: string } = { value: "cli", label: "Claude Code" };

export function AiSettings({ first }: { first?: boolean }) {
  const status = useAiStatus();
  const [error, setError] = useState("");
  const at = useRef<HTMLElement>(null);
  const ready = !!status;
  useEffect(() => {
    if (first && ready) at.current?.scrollIntoView?.({ block: "start" });
  }, [first, ready]);
  if (!status) return null;

  const { way, model, models, agreed, developer, key, mcp_line } = status;
  const choose = (change: Parameters<typeof chooseAi>[0]) => {
    setError("");
    chooseAi(change).catch((e) => setError(String(e)));
  };
  const pickModel = (
    <>
      <Picker
        ariaLabel="Model"
        value={model}
        options={models.map((m) => ({ value: m.id, label: m.name, title: m.say }))}
        onChange={(next) => choose({ model: next })}
      />
      <p>{models.find((m) => m.id === model)?.say}</p>
    </>
  );
  const allow = (
    <SwitchRow
      label="Let Claude see my recordings"
      hint="Pictures of a recording, its captions and where you clicked are sent to Anthropic when you ask for an edit."
      on={agreed}
      onChange={(on) => choose({ agreed: on })}
    />
  );
  const parts: Record<AiWay, ReactNode> = {
    key: (
      <>
        <p>
          Make a key at console.anthropic.com and paste it here. Anthropic charges your account for each edit
          you ask for.
        </p>
        <KeyField stored={key} label="Key from your Anthropic account" keep={setAiKey} />
        {pickModel}
        {allow}
      </>
    ),
    own: (
      <>
        <p>
          Paste this line into a terminal once. After that you can ask your own Claude to edit a recording,
          and its plan shows up in the editor.
        </p>
        <CopyText label="Line to add TCursor to Claude" text={mcp_line} />
        {allow}
      </>
    ),
    local: (
      <p>
        Uses Ollama, if you have it. It makes small plans, does not see effects, and nothing leaves this
        computer.
      </p>
    ),
    cli: (
      <>
        <p>For development. Runs Claude Code on this computer with the tools of TCursor.</p>
        {pickModel}
        {allow}
      </>
    ),
  };
  return (
    <section className="e-group e-ai" ref={at}>
      <h3>AI</h3>
      <Segmented
        ariaLabel="Which AI edits for you"
        value={way}
        options={developer ? [...WAYS, CLI] : WAYS}
        columns={developer ? 2 : undefined}
        onChange={(next) => choose({ way: next })}
      />
      {parts[way]}
      {error && <p className="e-err">{error}</p>}
    </section>
  );
}
