import type { Pose, Step } from "../../../../shared/words/types";
import { Segmented } from "../../../controls/Controls";
import { Seconds } from "../../parts/Seconds";
import { withPose } from "../model/motion/pose";
import {
  dropStep,
  partsOf,
  patchStep,
  sayStep,
  sayTiming,
  type Part,
  type StepAt,
} from "../model/motion/steps";
import { AROUNDS, BYS, EASES, ORDERS, whoOf, whoOptions } from "../model/options";
import { Pick } from "../parts/Choice";
import type { FreeProps } from "../parts/props";
import { Card } from "./card/Card";
import { PoseFields } from "./card/PoseFields";

const WAITS: Record<Part, string> = { come: "Waits", stay: "Begins at", leave: "Done early by" };

export function StepCard({
  w,
  send,
  it,
  part,
  len,
  open,
  onOpen,
}: FreeProps & { it: StepAt; part: Part; len: number; open: boolean; onOpen: () => void }) {
  const { step, at } = it;
  const patch = (change: Partial<Step>) => send(patchStep(w, at, change));
  const first = part === "come" && partsOf(w).come[0]?.at === at;
  const long = step.secs + (step.by === "all" ? 0 : step.spread);
  const from = part === "leave" ? len - step.at - long : step.at;
  const who = whoOptions(step.who);
  return (
    <Card
      name={sayStep(w, it, part)}
      says={sayTiming(step, part)}
      span={[from / len, (from + long) / len]}
      open={open}
      onOpen={onOpen}
      onDrop={() => void send(dropStep(w, at))}
    >
      <h4>{first ? "Starts out" : "Goes to"}</h4>
      {first ? (
        <PoseFields
          pose={w.from}
          onChange={(from_) => send({ from: from_ })}
          onDrop={(key) => send({ from: { [key]: null } as Partial<Pose> })}
        />
      ) : (
        <PoseFields
          pose={step.to}
          onChange={(change) => patch({ to: withPose(step.to, change) })}
          onDrop={(key) => patch({ to: withPose(step.to, {}, key) })}
        />
      )}
      <h4>Time</h4>
      <Seconds
        label={WAITS[part]}
        ms={Math.round(step.at * 1000)}
        max={part === "stay" ? Math.round(len * 1000) : undefined}
        none={part === "stay" ? "The start" : "No"}
        onChange={(ms) => void patch({ at: ms / 1000 })}
      />
      <Seconds
        label="Each takes"
        ms={Math.round(step.secs * 1000)}
        none="No time"
        onChange={(ms) => void patch({ secs: ms / 1000 })}
      />
      <Segmented value={step.by} options={BYS} onChange={(by) => void patch({ by })} ariaLabel="Moves by" />
      <Seconds
        label="Spread over"
        ms={Math.round(step.spread * 1000)}
        none="All at once"
        onChange={(ms) => void patch({ spread: ms / 1000 })}
      />
      <Pick label="Order" value={step.order} options={ORDERS} onChange={(order) => patch({ order })} />
      <Pick label="Feel" value={step.ease} options={EASES} onChange={(ease) => patch({ ease })} />
      <Pick
        label="For"
        value={who.value}
        options={who.options}
        onChange={(v) => patch({ who: whoOf(v, step.who) })}
      />
      <Pick label="Around" value={step.around} options={AROUNDS} onChange={(around) => patch({ around })} />
    </Card>
  );
}
