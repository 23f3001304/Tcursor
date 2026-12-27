import type { ReactNode } from "react";
import { Btn } from "../../../controls/Controls";
import type { Plan } from "../../../director/plan/usePlan";
import { CopyText } from "../../../director/way/CopyText";

const nameOf = (folder: string) => folder.split(/[\\/]/).pop() ?? folder;

export const askOwn = (folder: string, text: string) =>
  `Open my recording “${nameOf(folder)}” in TCursor and edit it. ${text}`;

// What has to happen before the AI can start on a request.
export function NeedsCard({ plan, folder, openAi }: { plan: Plan; folder: string; openAi: () => void }) {
  const { what, text } = plan.needs!;
  const card = (title: string, more: string, acts: ReactNode, body?: ReactNode) => (
    <div role="status">
      <b>{title}</b>
      <small>{more}</small>
      {body}
      <div className="e-ideas-acts">{acts}</div>
    </div>
  );
  const close = (label: string) => <Btn onClick={plan.quietDown}>{label}</Btn>;
  const settings = () => {
    plan.quietDown();
    openAi();
  };
  switch (what) {
    case "agree":
      return card(
        "Claude has to see your recording",
        "Pictures of this recording, its captions and where you clicked are sent to Anthropic. Nothing has been sent so far.",
        <>
          {close("Not now")}
          <Btn kind="solid" onClick={() => void plan.agree()}>
            Agree and start
          </Btn>
        </>,
      );
    case "key":
      return card(
        "Claude is not set up yet",
        "Add a key from your Anthropic account, or use the Claude you already have.",
        <>
          {close("Not now")}
          <Btn kind="solid" onClick={settings}>
            Set it up
          </Btn>
        </>,
      );
    case "own":
      return card(
        "Give this to your Claude",
        "Its plan shows up here when it is ready.",
        <>
          <Btn onClick={settings}>How to connect it</Btn>
          {close("Done")}
        </>,
        <CopyText label="Text for your Claude" text={askOwn(folder, text)} />,
      );
  }
}
