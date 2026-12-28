import { Btn } from "../../../controls/Controls";
import type { Objects } from "../../../hooks/doc/useObjects";
import { FetchNote } from "../../../inspectors/only/FetchNote";
import "../../../director/way/ai.css";

// The models that find people and things of any shape: fetched once, and removed again here.
export function FindingSettings({ objects }: { objects: Objects }) {
  const { models, fetching, fetchWhy, remove } = objects;
  if (!models) return null;
  const some = models.there || models.left !== null;
  return (
    <section className="e-group e-ai">
      <h3>Finding objects</h3>
      <FetchNote objects={objects} />
      {some && !fetching && (
        <div className="e-ai-row">
          <span>{models.there ? `Ready on this computer, ${models.size}` : "Some of it is there"}</span>
          <Btn kind="soft" onClick={remove}>
            Remove
          </Btn>
        </div>
      )}
      {models.there && fetchWhy && (
        <p className="e-err" role="alert">
          {fetchWhy}
        </p>
      )}
    </section>
  );
}
