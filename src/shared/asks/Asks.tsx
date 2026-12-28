import { useEffect, useState } from "react";
import { Btn } from "../../editor/controls/Controls";
import { Sheet } from "../../editor/shell/dialogs/Sheet";
import { asksAnswer, asksWaiting, type Ask } from "../ipc/demo";
import "./asks.css";

const EVERY_MS = 2000;
const PROGRAMS: Record<string, string> = { blender: "Blender", after_effects: "After Effects" };

function words(a: Ask) {
  if (a.kind === "site")
    return {
      title: `May the AI record on ${a.host}?`,
      say: "TCursor opens it in a browser of its own, without your sign-ins, and does these steps.",
    };
  if (a.kind === "words")
    return {
      title: `May the AI send this to ${a.host}?`,
      say: `“${a.words}” is sent twice, once to rehearse and once for the film. Your yes counts for these words only.`,
    };
  const program = PROGRAMS[a.program] ?? a.program;
  return {
    title: `May the AI use ${program}?`,
    say: `It wrote this script for ${program}. Your yes counts for this project, also for its next scripts.`,
  };
}

// What an AI wants to do and only the person may allow. It may run in another program, so this looks for it.
export function Asks() {
  const [ask, setAsk] = useState<Ask | null>(null);
  const [shown, setShown] = useState<Ask | null>(null);
  useEffect(() => {
    let live = true;
    const look = () =>
      asksWaiting().then(
        (all) => {
          if (!live) return;
          setAsk((was) => all.find((a) => a.id === was?.id) ?? all[0] ?? null);
          if (all[0]) setShown((was) => all.find((a) => a.id === was?.id) ?? all[0]);
        },
        () => {},
      );
    void look();
    const timer = setInterval(look, EVERY_MS);
    return () => {
      live = false;
      clearInterval(timer);
    };
  }, []);
  const answer = (yes: boolean) => {
    if (!ask) return;
    setAsk(null);
    void asksAnswer(ask.id, yes).catch(() => {});
  };
  const said = shown && words(shown);
  return (
    <Sheet open={ask !== null} title={said?.title ?? ""} size="ask" onClose={() => answer(false)}>
      <p>{said?.say}</p>
      {shown?.text && <pre className="e-asked">{shown.text}</pre>}
      <div className="e-dlg-acts" data-start>
        <Btn kind="soft" onClick={() => answer(false)}>
          No
        </Btn>
        <Btn kind="solid" onClick={() => answer(true)}>
          Allow
        </Btn>
      </div>
    </Sheet>
  );
}
