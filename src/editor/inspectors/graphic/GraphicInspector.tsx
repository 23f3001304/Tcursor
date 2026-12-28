import { useState } from "react";
import { IconSparkles } from "@tabler/icons-react";
import { placedParts } from "../../../shared/art/read/parts";
import type { ArtChange } from "../../../shared/art/types";
import { graphicTry } from "../../../shared/ipc/graphics";
import { entryOf } from "../../../shared/looks/catalog";
import type { LookChange } from "../../../shared/looks/types";
import { startAsk } from "../../ask/startAsk";
import { Btn, Item, Picker, SwitchRow } from "../../controls/Controls";
import type { LookEdits } from "../../hooks/edits/makeLooks";
import type { Graphic } from "../../model/graphic";
import { StandFields } from "../look/stand/StandFields";
import type { ItemProps } from "../parts/item";
import { Times } from "../parts/Times";
import { InnerFields } from "./layers/InnerFields";
import { Layers } from "./layers/Layers";
import { BehindFields } from "./look/BehindFields";
import { StyleFields } from "./look/StyleFields";
import { KeepGraphic } from "./parts/KeepGraphic";
import { SWAPS } from "./parts/swaps";
import { TableFields } from "./words/TableFields";
import { WordsFields } from "./words/WordsFields";
import "../free/free.css";
import "./graphic.css";

const NOT_DONE = "That did not work, so nothing was changed.";

export interface GraphicPageProps extends ItemProps {
  look: Graphic;
  edits: LookEdits;
  onRemove: () => void;
}

export function GraphicInspector({ look, ids, room, onApply, edits, onRemove }: GraphicPageProps) {
  const [why, setWhy] = useState("");
  const { art } = look;
  const one = ids.length === 1;
  const change = (c: LookChange) => onApply({ op: "update_look", id: look.id, ...c });
  // The engine leaves out a change that it does not understand, so it is asked first and says why.
  const send = async (c: ArtChange) => {
    try {
      await graphicTry(art, c);
    } catch (e) {
      return setWhy(typeof e === "string" ? e : NOT_DONE);
    }
    setWhy("");
    return change({ art: c });
  };
  const own = { art, send };
  const inner = one ? placedParts(art.parts).filter(({ part }) => part.art && part.id) : [];
  return (
    <>
      {why && (
        <Item>
          <p className="e-err" role="alert">
            {why}
          </p>
        </Item>
      )}
      {one && (
        <Item>
          <WordsFields {...own} />
          <TableFields {...own} />
        </Item>
      )}
      {inner.map(({ part }) => (
        <InnerFields key={part.id} part={part} send={send} />
      ))}
      <Item>
        <StyleFields {...own} />
      </Item>
      <StandFields look={look} entry={entryOf(look.look)!} what="All of it" dims={false} send={change} />
      <Item>
        <BehindFields {...own} />
      </Item>
      {one && (
        <Item>
          <SwitchRow
            label="Whole video"
            hint={look.whole ? "On from start to end" : undefined}
            on={look.whole}
            onChange={(on) => void edits.setWhole(look.id, on)}
          />
          <Times
            s={look.start_ms}
            e={look.end_ms}
            room={look.whole ? null : room}
            onStart={(start_ms) => void change({ start_ms })}
            onEnd={(end_ms) => void change({ end_ms })}
          />
        </Item>
      )}
      <Item>
        {one && <Layers {...own} />}
        <Picker
          value={art.like ?? ""}
          options={SWAPS}
          onChange={(key) => void edits.swapGraphic(ids, key)}
          ariaLabel="Swap for another graphic"
          label="Swap for another"
        />
        {one && (
          <Btn
            kind="soft"
            icon={<IconSparkles size={15} stroke={1.8} />}
            onClick={() => startAsk("Change this graphic: ")}
          >
            Ask the AI to change it
          </Btn>
        )}
        {one && <KeepGraphic art={art} />}
        <div className="e-pair">
          <Btn kind="soft" title="Back to how it was when it was added" onClick={() => void edits.reset(ids)}>
            Reset
          </Btn>
          <Btn kind="soft" onClick={onRemove}>
            Remove
          </Btn>
        </div>
      </Item>
    </>
  );
}
