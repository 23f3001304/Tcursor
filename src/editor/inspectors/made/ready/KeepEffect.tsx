import { useState } from "react";
import { IconBookmark } from "@tabler/icons-react";
import type { OwnEffect, Settings } from "../../../../hud/settings/settings";
import type { Look } from "../../../../shared/looks/types";
import { Btn } from "../../../controls/Controls";
import { addOwn } from "../../../panels/effects/yours/ownEffects";
import { LookName } from "../../../panels/layout/LookName";
import { nameError } from "../../../panels/layout/named";

export interface OwnEffects {
  all: readonly OwnEffect[];
  write: (change: (s: Settings) => Settings) => void;
}

export function KeepEffect({ look, own }: { look: Look; own: OwnEffects }) {
  const [open, setOpen] = useState(false);
  const [kept, setKept] = useState("");
  if (!open)
    return (
      <>
        <Btn kind="soft" icon={<IconBookmark size={15} stroke={1.8} />} onClick={() => setOpen(true)}>
          Keep this effect
        </Btn>
        {kept && <p role="status">{`"${kept}" is in Effects, under Yours.`}</p>}
      </>
    );
  return (
    <LookName
      what="effect"
      initial={look.made?.name ?? ""}
      check={(n) => nameError(n, own.all)}
      onCancel={() => setOpen(false)}
      onCommit={(n) => {
        own.write((s) => addOwn(s, n, look));
        setKept(n);
        setOpen(false);
      }}
    />
  );
}
