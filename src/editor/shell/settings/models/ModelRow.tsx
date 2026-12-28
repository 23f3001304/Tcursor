import { useState } from "react";
import { IconCircleCheckFilled } from "@tabler/icons-react";
import type { ModelKey, Models } from "../../../../shared/ipc/models";
import { Btn } from "../../../controls/Controls";
import { fetchModel, removeModel, stopModel, useFar, useModels } from "../../../hooks/models/models";
import { Doing } from "../../../panels/captions/Doing";
import { NAMES, gb, size, tooSmall } from "./copy";
import "./models.css";

// One download: whether it is there, how far it is, and what can be done with it. INVARIANT: the button names the
// size, and pressing it is the only way anything is ever downloaded.
export function ModelRow({ of, name }: { of: ModelKey; name?: string }) {
  const all = useModels();
  const far = useFar();
  const [why, setWhy] = useState("");
  const [sure, setSure] = useState(false);
  const line = all?.packs.find((p) => p.key === of);
  if (!line) return null;

  const tried = (work: Promise<Models>) => {
    setWhy("");
    setSure(false);
    work.catch((e: unknown) => setWhy(String(e)));
  };
  const get = (say: string) => (
    <Btn kind="soft" disabled={all!.moving} onClick={() => tried(fetchModel(of))}>
      {say}
    </Btn>
  );
  const stop = (say: string) => (
    <Btn kind="soft" onClick={() => tried(stopModel(of))}>
      {say}
    </Btn>
  );
  const remove = line.have > 0 && (
    <Btn kind="soft" label={`Remove ${name ?? NAMES[of].name}`} onClick={() => setSure(true)}>
      Remove
    </Btn>
  );
  const [there, whole] = [size(line.have), size(line.bytes)];
  const trouble = why || (line.state === "failed" ? line.why : "");
  const small = tooSmall(of, all!.card) && line.state !== "ready";

  const part = far?.key === of ? far.far : line.have / line.bytes;
  const now = {
    missing: "Not downloaded",
    part: `${there} of ${whole} is there`,
    failed: line.have > 0 ? `${there} of ${whole} is there` : "Not downloaded",
    waiting: "Waits for its turn",
    fetching: <Doing label={`${size(part * line.bytes)} of ${whole}`} pct={part * 100} />,
    ready: (
      <span className="e-model-ok">
        <IconCircleCheckFilled size={16} aria-hidden />
        {`Ready, ${whole}`}
      </span>
    ),
  }[line.state];
  const buttons = {
    missing: get(`Download ${whole}`),
    part: get(`Download ${size(line.bytes - line.have)}`),
    failed: get("Try again"),
    waiting: stop("Cancel"),
    fetching: stop("Stop"),
    ready: null,
  }[line.state];
  return (
    <div className="e-model-row" data-state={line.state}>
      <div className="e-model-now">
        <div>
          {name && <b>{name}</b>}
          {sure ? `Remove ${there} from this computer?` : now}
        </div>
        {sure ? (
          <>
            <Btn kind="soft" onClick={() => setSure(false)}>
              Keep it
            </Btn>
            <Btn kind="danger" onClick={() => tried(removeModel(of))}>
              Remove
            </Btn>
          </>
        ) : (
          <>
            {line.state !== "fetching" && line.state !== "waiting" && remove}
            {buttons}
          </>
        )}
      </div>
      {small && (
        <p>{`Made for a graphics card with ${NAMES[of].card} GB. Yours has ${gb(all!.card!.all)}.`}</p>
      )}
      {trouble && (
        <p className="e-err" role="alert">
          {trouble}
        </p>
      )}
    </div>
  );
}
