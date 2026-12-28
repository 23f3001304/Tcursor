import type { MakePack } from "../../../../shared/ipc/make";
import { Btn } from "../../../controls/Controls";
import { fetchPack, removePack, stopFetching, useFetching } from "../../../hooks/make/setup";
import { Doing } from "../../../panels/captions/Doing";

// What is fetched once for this computer. INVARIANT: the button names the size, and pressing it is the only
// way anything is ever fetched.
export function PackRow({ pack, tried }: { pack: MakePack; tried: (work: Promise<unknown>) => void }) {
  const now = useFetching();
  if (pack.busy)
    return (
      <>
        <Doing label={now?.line ?? "Connecting"} pct={(now?.part ?? 0) * 100} />
        <Btn kind="soft" onClick={() => tried(stopFetching())}>
          Stop
        </Btn>
      </>
    );
  const remove = (
    <Btn kind="soft" onClick={() => tried(removePack(pack.key))}>
      Remove
    </Btn>
  );
  if (!pack.left)
    return (
      <div className="e-ai-row">
        <span>Ready on this computer, {pack.size}</span>
        {remove}
      </div>
    );
  const what = pack.begun ? `Fetch the other ${pack.left}` : `Fetch ${pack.size}`;
  return (
    <div className="e-ai-row">
      <span>{pack.begun ? "Some of it is there" : "Not there yet"}</span>
      <span>
        {pack.begun && remove}
        <Btn kind="soft" disabled={now !== null} onClick={() => tried(fetchPack(pack.key))}>
          {what}
        </Btn>
      </span>
    </div>
  );
}
