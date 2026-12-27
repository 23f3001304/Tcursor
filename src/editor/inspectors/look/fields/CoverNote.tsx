import { coverOf, titleOf } from "../../../../shared/looks/look";
import type { Look } from "../../../../shared/looks/types";
import { Btn, Item } from "../../../controls/Controls";

export function CoverNote({
  look,
  looks,
  onFront,
}: {
  look: Look;
  looks: readonly Look[];
  onFront: () => void;
}) {
  const cover = coverOf(look, looks);
  if (!cover) return null;
  const by = titleOf(cover.by);
  return (
    <Item>
      <p>
        {by === titleOf(look) ? "Another " : ""}
        {by} covers {cover.full ? "this" : "a part of this"}. Only one change-over can run at a time.
      </p>
      <Btn kind="soft" onClick={onFront}>
        Show this one instead
      </Btn>
    </Item>
  );
}
