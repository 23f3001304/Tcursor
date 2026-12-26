import { IconPlus } from "@tabler/icons-react";
import { AskBox } from "../../ask/box/AskBox";
import { Btn } from "../../controls/Controls";
import type { ShellProps } from "../../shell/shellProps";
import type { Engine } from "../engine/Engine";
import type { Look } from "../engine/state";
import type { Block } from "../model/blocks";
import { Deck } from "./Deck";
import { openAddFrom } from "./openAdd";
import { ZoomControl } from "./ZoomControl";

export function Tools({
  p,
  blocks,
  line,
  look,
}: {
  p: ShellProps;
  blocks: readonly Block[];
  line: Engine | null;
  look: Look;
}) {
  return (
    <div className="e-tools">
      <div className="e-tools-l">
        <Btn
          kind="add"
          title="Add an effect (A)"
          icon={<IconPlus size={17} stroke={2.2} />}
          onClick={() => openAddFrom(p.lineUi)}
        >
          Add
        </Btn>
        <AskBox p={p} />
      </div>
      <Deck p={p} blocks={blocks} />
      <ZoomControl line={line} look={look} />
    </div>
  );
}
