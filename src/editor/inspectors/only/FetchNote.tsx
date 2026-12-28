import { Btn } from "../../controls/Controls";
import type { Objects } from "../../hooks/doc/useObjects";

// What the models would add, how large they are, and the button that fetches them. Nothing once they are there.
export function FetchNote({ objects }: { objects: Objects }) {
  const { models, fetching, fetchWhy } = objects;
  if (!models || models.there) return null;
  if (fetching)
    return (
      <div className="e-busy" role="status">
        <span>Fetching, {Math.round(fetching.part * 100)}%</span>
        <Btn kind="soft" onClick={objects.stopFetch}>
          Stop
        </Btn>
      </div>
    );
  return (
    <>
      <p>
        Boxes, cards and buttons work now. To cut out people and things of any shape,{" "}
        {models.left ?? models.size} have to be fetched once. They run on this computer.
      </p>
      {fetchWhy && (
        <p className="e-err" role="alert">
          {fetchWhy}
        </p>
      )}
      <Btn kind="soft" onClick={objects.fetch}>
        Fetch {models.left ?? models.size}
      </Btn>
    </>
  );
}
