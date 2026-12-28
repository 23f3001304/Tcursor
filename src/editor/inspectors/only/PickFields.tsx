import { Btn, Slider } from "../../controls/Controls";
import type { Objects } from "../../hooks/doc/useObjects";
import type { Pick, Picking } from "../../hooks/input/usePicking";
import { FetchNote } from "./FetchNote";

const ROUNDEST = 120;

// The page while the object is being shown in the picture.
export function PickFields({
  pick,
  picking,
  objects,
  hasWebcam,
  name,
}: {
  pick: Pick;
  picking: Picking;
  objects: Objects;
  hasWebcam: boolean;
  // What it is called when nobody gives it a name.
  name: string;
}) {
  const { draft } = pick;
  const ready = !!draft && !pick.busy && !pick.why;
  return (
    <>
      <p>Click it in the picture, or drag a box around it. Another click adds a part or takes one away.</p>
      {hasWebcam && objects.models?.there && draft?.of !== "cam" && (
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
      <FetchNote objects={objects} />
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
