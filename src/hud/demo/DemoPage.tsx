import { useEffect } from "react";
import { motion } from "motion/react";
import { IconPlus, IconRoute, IconSend, IconWorld } from "@tabler/icons-react";
import { Btn, Item, Picker, Rise, Segmented } from "../../editor/controls/Controls";
import { QUICK } from "../../editor/controls/springs";
import { parseTarget, type DisplayInfo } from "../devices/selectDevices";
import { StepRow } from "./StepRow";
import { as, complete } from "./steps";
import { useDemo } from "./useDemo";
import "../../editor/shell/side/side.css";
import "./demo.css";

const PLACES = [
  { value: "site", label: "Website" },
  { value: "window", label: "Open window" },
] as const;
const SHAPES = [
  { value: "wide", label: "Wide" },
  { value: "tall", label: "Upright" },
] as const;
const LINE = { size: 16, stroke: 1.8 };
const BLIND = "TCursor cannot see yet: the model for that is not on this computer.";
const WALKS = "It can walk down a page, and it plays the steps you write, with the names that stand there.";
const PLAYS = "It plays the steps you write, with the names that stand there.";
const HANDS_OFF = "TCursor uses your mouse for this. Move it, or press Esc, and it stops at once.";

export function DemoPage({
  targets,
  findTargets,
  onDone,
}: {
  targets: DisplayInfo[];
  findTargets: () => void;
  onDone: (folder: string) => Promise<void>;
}) {
  useEffect(findTargets, [findTargets]);
  const { wish, change, doing, now, stop, ready, plan, film, allow, halt, open, close } = useDemo(onDone);
  const { steps } = wish;
  const windows = targets
    .map((t, i) => ({ value: t.id, label: parseTarget(t, i).name, kind: t.kind }))
    .filter((t) => t.kind === "window");
  const there = wish.window ? windows.some((w) => w.value === wish.at) : wish.at.trim() !== "";
  const set = (i: number, by: number, ...put: typeof steps) =>
    change({ steps: [...steps.slice(0, i), ...put, ...steps.slice(i + by)] });
  const can = there && steps.length > 0 && steps.every(complete);
  return (
    <>
      <div className="e-roll">
        <Rise id="demo">
          <Item>
            <Segmented
              ariaLabel="Where"
              value={wish.window ? "window" : "site"}
              options={[...PLACES]}
              onChange={(v) => change({ window: v === "window", at: "", steps: [] })}
            />
            {wish.window ? (
              <Picker
                ariaLabel="Which window"
                value={wish.at}
                label={there ? undefined : "Choose a window"}
                options={windows}
                onChange={(at) => change({ at })}
              />
            ) : (
              <input
                className="e-input"
                value={wish.at}
                placeholder="www.yourproduct.com"
                aria-label="Address"
                spellCheck={false}
                onChange={(e) => change({ at: e.target.value })}
              />
            )}
            <textarea
              className="e-input"
              rows={2}
              maxLength={300}
              value={wish.show}
              placeholder="What should it show? One sentence."
              aria-label="What it shows"
              onChange={(e) => change({ show: e.target.value })}
            />
            {!wish.window && (
              <Segmented
                ariaLabel="Shape"
                value={wish.tall ? "tall" : "wide"}
                options={[...SHAPES]}
                onChange={(v) => change({ tall: v === "tall" })}
              />
            )}
          </Item>
          <Item>
            <h3>Steps</h3>
            {!ready.eyes && steps.length === 0 && (
              <p>
                {BLIND} {wish.window ? PLAYS : WALKS}
              </p>
            )}
            {steps.length > 0 && (
              <ol className="h-steps">
                {steps.map((s, i) => (
                  <StepRow
                    key={i}
                    step={s}
                    nth={i + 1}
                    wrong={stop?.step === i + 1 ? stop.why : null}
                    onChange={(to) => set(i, 1, to)}
                    onUp={i > 0 ? () => set(i - 1, 2, s, steps[i - 1]) : undefined}
                    onRemove={() => set(i, 1)}
                  />
                ))}
              </ol>
            )}
            <div className="h-step-acts">
              <Btn
                kind="soft"
                icon={<IconRoute {...LINE} />}
                disabled={!there || !!doing || (wish.window && !ready.eyes)}
                onClick={plan}
              >
                {steps.length ? "Plan again" : "Plan the steps"}
              </Btn>
              <Btn
                kind="soft"
                icon={<IconPlus {...LINE} />}
                onClick={() => set(steps.length, 0, as("click"))}
              >
                Add a step
              </Btn>
            </div>
          </Item>
        </Rise>
      </div>
      <footer className="h-foot h-demo-foot">
        {stop && stop.step === 0 && <p role="alert">{stop.why}</p>}
        {stop?.person && !wish.window && !ready.open && (
          <Btn kind="soft" icon={<IconWorld {...LINE} />} onClick={open}>
            Open the page and do it yourself
          </Btn>
        )}
        {stop?.ask && (
          <Btn kind="soft" icon={<IconSend {...LINE} />} onClick={allow}>
            Allow it for this film
          </Btn>
        )}
        {ready.open && !doing && (
          <div className="h-demo-open">
            <p>Do your part in the window that opened. Leave it open and press Record.</p>
            <Btn kind="soft" onClick={close}>
              Close it
            </Btn>
          </div>
        )}
        {wish.window && <p>{HANDS_OFF}</p>}
        {doing ? (
          <div className="h-record busy">
            <span className="h-done" style={{ width: `${Math.round(now.part * 100)}%` }} />
            <span role="status">{now.line || "One moment"}</span>
            <button type="button" className="h-stop" onClick={halt}>
              Stop
            </button>
          </div>
        ) : (
          <motion.button
            type="button"
            className="h-record"
            disabled={!can}
            whileTap={{ scale: 0.98 }}
            transition={QUICK}
            onClick={film}
          >
            <i />
            <span>Record</span>
          </motion.button>
        )}
      </footer>
    </>
  );
}
