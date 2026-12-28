import { useRef, useState } from "react";
import { graphicOf } from "../../../shared/art/ready";
import { Item, Picker } from "../../controls/Controls";
import { useAssets } from "../../hooks/assets/assets";
import { usePhotos } from "../../hooks/assets/photos";
import { dressed, readStyle, writeStyle } from "../../model/graphic";
import type { ShellProps } from "../../shell/shellProps";
import { findThings } from "../../timeline/add/findThings";
import { Pulled } from "../../timeline/add/Pulled";
import { useCarry } from "../../timeline/add/useCarry";
import { assetThing, GRAPHIC_THINGS } from "../../timeline/model/graphicThings";
import { wantsWords } from "../../timeline/model/lookThings";
import { keyOf, type Thing } from "../../timeline/model/things";
import { Gallery, type Card } from "../effects/gallery/Gallery";
import { ThingArt, useStills } from "../effects/gallery/ThingArt";
import { Find } from "../effects/pages/Find";
import { Shelf } from "../effects/shelves/Shelf";
import { useShelves } from "../effects/shelves/useShelves";
import { GRAPHIC_SHELVES, thingsOn, type GraphicShelf } from "./shelves";
import { StyleRow } from "./style/StyleRow";
import { AssetShelf } from "./yours/AssetShelf";
import { useAddFiles } from "./yours/useAddFiles";
import { useFileDrop } from "./yours/useFileDrop";

const [YOURS, STYLE, ...REST] = GRAPHIC_SHELVES;
const GROUPS = REST.filter((s) => s.value !== "photos");

export function GraphicsPanel({ p }: { p: ShellProps }) {
  const page = useRef<HTMLDivElement>(null);
  const { here, goTo } = useShelves<GraphicShelf>(page, YOURS.value);
  const [query, setQuery] = useState("");
  const [style, setStyle] = useState(readStyle);
  const assets = useAssets();
  const photos = usePhotos();
  const pics = useStills(p);
  const files = useAddFiles();
  const { over, bind } = useFileDrop((all) => {
    setQuery("");
    goTo(YOURS.value);
    void files.take(all);
  });
  const made = (thing: Thing, ids: readonly string[]) => {
    if (ids.length && wantsWords(thing)) p.focusWords();
  };
  const carry = useCarry(p.line.current, (thing, spot) => {
    void p.edits.place(thing, spot).then((ids) => made(thing, ids));
  });
  const add = async (t: Thing) => made(t, await p.edits.add(t));
  const card = (t: Thing): Card => {
    const say = graphicOf(t.art!.like!)?.say;
    return {
      key: keyOf(t),
      name: t.name,
      title: say ?? t.hint,
      sub: say ?? t.hint,
      art: <ThingArt of={dressed(t)} pics={pics} />,
      run: () => void add(t),
      thing: t,
    };
  };
  const everything = [...assets.map(assetThing), ...GRAPHIC_THINGS, ...photos.map(assetThing)];
  const found = query.trim() ? findThings(everything, query) : null;
  return (
    <div ref={page} className={`e-effects e-graphics${over ? " over" : ""}`} {...bind}>
      <div className={`e-bar${found ? " wide" : ""}`}>
        <Find value={query} onChange={setQuery} among={everything.length} label="Find a graphic" />
        {!found && <Picker value={here} options={[...GRAPHIC_SHELVES]} onChange={goTo} ariaLabel="Go to" />}
      </div>
      {found ? (
        <Item>
          {found.length ? (
            <Gallery label="Found" cards={found.map(card)} carry={carry} />
          ) : (
            <p>No graphic by that name.</p>
          )}
        </Item>
      ) : (
        <>
          <Shelf of={YOURS.value} name={YOURS.label} count={assets.length || undefined}>
            <AssetShelf
              all={assets}
              files={files}
              over={over}
              pics={pics}
              carry={carry}
              onAdd={(t) => void add(t)}
              openMaking={p.openMaking}
            />
          </Shelf>
          <Shelf of={STYLE.value} name={STYLE.label}>
            <p>New graphics are added in this style. You can change it on each one later.</p>
            <StyleRow
              value={style}
              onChange={(key) => {
                writeStyle(key);
                setStyle(key);
              }}
            />
          </Shelf>
          {GROUPS.map(({ value, label }) => (
            <Shelf key={value} of={value} name={label} count={thingsOn(label).length}>
              <Gallery label={label} cards={thingsOn(label).map(card)} carry={carry} />
            </Shelf>
          ))}
          {photos.length > 0 && (
            <Shelf of="photos" name="Photos" count={photos.length}>
              <p>
                They come with TCursor, for you and the AI. A picture model made them, and nobody in them is
                real.
              </p>
              <Gallery label="Photos" cards={photos.map(assetThing).map(card)} carry={carry} />
            </Shelf>
          )}
        </>
      )}
      <Pulled carry={carry} art={(t) => <ThingArt of={t} pics={pics} />} />
    </div>
  );
}
