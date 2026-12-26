import type { Cut } from "../../../shared/edit";
import { Btn, Disclosure, Item } from "../../controls/Controls";
import { seconds } from "../../util/clock";
import { applyEach, type ItemProps, type PatchOf } from "../parts/item";
import { Times } from "../parts/Times";
import { totalMs } from "./timeModel";

export function CutInspector({ cuts, ids, room, onApply }: ItemProps & { cuts: readonly Cut[] }) {
  const cut = cuts[0];
  const upd = (patch: PatchOf<"update_cut">) => void onApply({ op: "update_cut", id: cut.id, ...patch });
  return (
    <>
      <Item>
        <p>This hides {seconds(totalMs(cuts))}. Nothing is deleted from your recording.</p>
        <Btn kind="soft" onClick={() => applyEach(ids, onApply, (id) => [{ op: "remove_cut", id }])}>
          {cuts.length > 1 ? "Bring them back" : "Bring it back"}
        </Btn>
      </Item>
      {room && (
        <Item>
          <Disclosure id="cut">
            <Times
              s={cut.start_ms}
              e={cut.end_ms}
              room={room}
              onStart={(start_ms) => upd({ start_ms })}
              onEnd={(end_ms) => upd({ end_ms })}
            />
          </Disclosure>
        </Item>
      )}
    </>
  );
}
