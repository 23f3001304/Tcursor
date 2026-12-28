import { Btn, Slider } from "../../controls/Controls";
import { useModel } from "../../hooks/models/models";
import type { Pick, Picking } from "../../hooks/input/usePicking";
import { FetchNote } from "./FetchNote";

const ROUNDEST = 120;

// The page while the object is being shown in the picture.
export function PickFields({
  pick,
  picking,
  hasWebcam,
  name,
}: {
  pick: Pick;
  picking: Picking;
  hasWebcam: boolean;
  // What it is called when nobody gives it a name.
  name: string;
}) {
  const { draft } = pick;
  const models = useModel("finding")?.state === "ready";
  const ready = !!draft && !pick.busy && !pick.why;
  return (
    <>
      <p>
        Click it in the picture, or drag a box around it. Another click adds a part or takes one away. On a
        card it finds what lies there.
      </p>
      {hasWebcam && models && draft?.of !== "cam" && (
        <Btn kind="soft" onClick={picking.person}>
          Me, in the webcam
        </Btn>
      )}
      {pick.why && (
        <p className="e-err" role="alert">
          {pick.why}
        </p>
      )}
      {ready && (
        <input
          className="e-input"
          value={pick.name}
          placeholder={draft.kind === "person" ? "Me" : name}
          aria-label="Name of the object"
          maxLength={40}
          onChange={(e) => picking.change({ name: e.target.value })}
          onKeyDown={(e) => e.key === "Enter" && picking.done()}
        />
      )}
      {ready && draft.kind === "box" && (
        <Slider
          min={0}
          max={Math.max(ROUNDEST, Math.round(draft.round ?? 0))}
          step={1}
          value={Math.round(draft.round ?? 0)}
          onChange={(round) => picking.change({ round })}
          label="Round corners"
        />
      )}
      <FetchNote />
      <div className="e-pair">
        <Btn kind="solid" disabled={!ready} onClick={picking.done}>
          Use this
        </Btn>
        <Btn kind="soft" onClick={picking.stop}>
          Cancel
        </Btn>
      </div>
    </>
  );
}
