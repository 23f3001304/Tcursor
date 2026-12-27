import { useState } from "react";
import { IconBookmark } from "@tabler/icons-react";
import type { Art } from "../../../../shared/art/types";
import { Btn } from "../../../controls/Controls";
import { keepGraphic, useAssets } from "../../../hooks/assets/assets";
import { LookName } from "../../../panels/layout/LookName";
import { nameError } from "../../../panels/layout/named";

const FAILED = "It could not be kept.";
const MOST = 40;

export function KeepGraphic({ art }: { art: Art }) {
  const [open, setOpen] = useState(false);
  const [said, setSaid] = useState("");
  const all = useAssets();
  if (!open)
    return (
      <>
        <Btn kind="soft" icon={<IconBookmark size={15} stroke={1.8} />} onClick={() => setOpen(true)}>
          Keep for later
        </Btn>
        {said && <p role="status">{said}</p>}
      </>
    );
  return (
    <LookName
      what="graphic"
      initial={art.say.slice(0, MOST)}
      check={(n) => nameError(n, all)}
      onCancel={() => setOpen(false)}
      onCommit={(n) => {
        setOpen(false);
        keepGraphic(art, n).then(
          (a) => setSaid(`"${a.name}" is in Graphics, under Yours.`),
          (e) => setSaid(typeof e === "string" ? e : FAILED),
        );
      }}
    />
  );
}
