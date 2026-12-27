import type { ReactNode } from "react";
import { Item, Slider } from "../../../controls/Controls";
import { WARP_SLOTS } from "../formula/formulas";
import { OwnFormula } from "../formula/OwnFormula";
import { CASES, FONTS, PATHS, SHOWS, SIDES } from "../model/options";
import { Choice, Pick } from "../parts/Choice";
import type { FreeProps } from "../parts/props";
import { Share } from "../parts/Share";
import { isCut, LettersFold, NARROWEST, WIDEST } from "../words/LettersFold";
import { PlaceFold } from "../words/PlaceFold";

const LARGEST = 0.4;
const FLATTEST = 0.05;

export function WordsTab({ time, ...p }: FreeProps & { time: ReactNode }) {
  const { w, send } = p;
  const { face, spot } = w;
  const straight = spot.path === "straight";
  // An arc without a bend is a straight line, which reads as a choice that does nothing.
  const bent = Math.abs(spot.bend) < FLATTEST ? { bend: 0.5 } : {};
  return (
    <>
      <Item>
        <Pick
          label="Letters"
          value={face.font as (typeof FONTS)[number]["value"]}
          options={FONTS}
          onChange={(font) => send({ face: { font } })}
        />
        <Slider
          min={1}
          max={1000}
          step={1}
          value={face.weight}
          onChange={(weight) => void send({ face: { weight } })}
          label="Weight"
        />
        <Slider
          min={NARROWEST}
          max={WIDEST}
          step={1}
          value={face.width}
          onChange={(width) => void send({ face: { width } })}
          disabled={!isCut(face.font)}
          label="Width"
          formatValue={(v) => `${Math.round(v)}%`}
        />
        <Share
          label="Size"
          value={face.size}
          min={0.02}
          max={LARGEST}
          disabled={face.fill}
          onChange={(size) => send({ face: { size } })}
        />
        <Choice
          label="Case"
          value={face.case}
          options={CASES}
          onChange={(v) => send({ face: { case: v } })}
        />
        <Choice
          label="Side"
          value={face.side}
          options={SIDES}
          onChange={(side) => send({ face: { side } })}
        />
        <Choice label="Shown" value={w.show} options={SHOWS} onChange={(show) => send({ show })} />
      </Item>
      <Item>
        <Choice
          label="Shape"
          value={spot.path}
          options={PATHS}
          onChange={(path) => send({ spot: { path, ...(path === "straight" ? {} : bent) } })}
        />
        <Slider
          min={-100}
          max={100}
          step={1}
          value={Math.round(spot.bend * 100)}
          onChange={(v) => void send({ spot: { bend: v / 100 } })}
          disabled={straight}
          label="Bend"
          formatValue={(v) => `${Math.round(v)}%`}
        />
      </Item>
      {time && <Item>{time}</Item>}
      <Item>
        <LettersFold {...p} />
        <PlaceFold {...p} />
        <OwnFormula id="free-warp" slots={WARP_SLOTS} {...p} />
      </Item>
    </>
  );
}
