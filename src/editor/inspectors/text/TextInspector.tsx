import type { TextAnim, TextItem } from "../../../shared/edit";
import { Btn, Cards, Disclosure, Item, Segmented } from "../../controls/Controls";
import { TEXT_STYLE_OPTIONS } from "../../panels/textStyles";
import { choice, type ItemProps, type PatchOf } from "../parts/item";
import { ANIM_OPTIONS, slideIsPointless } from "./textModel";
import { TextTuning } from "./TextTuning";
import { Words } from "./fields/Words";

export function TextInspector({
  item,
  ids,
  room,
  onApply,
  onFree,
}: ItemProps & { item: TextItem; onFree: () => void }) {
  const upd = (patch: PatchOf<"update_text">) => onApply({ op: "update_text", id: item.id, ...patch });
  const ways = ANIM_OPTIONS.map((o) => ({
    value: o.value as TextAnim,
    label: o.label,
    title: o.value === "slide" && slideIsPointless(item.pos) ? "Fades here, the middle has no edge" : o.label,
  }));
  return (
    <>
      {ids.length < 2 && (
        <Item>
          <Words
            key={`words-${item.id}`}
            name="Words"
            rows={2}
            value={item.text}
            onChange={(text) => upd({ text })}
          />
          <Words
            key={`second-${item.id}`}
            name="Second line"
            placeholder="Second line"
            value={item.sub ?? ""}
            onChange={(sub) => upd({ sub: sub || null })}
          />
        </Item>
      )}
      <Item>
        <Cards
          label="Style"
          cols={4}
          options={TEXT_STYLE_OPTIONS.map((s) => ({
            ...s,
            art: (
              <span className={`e-card-pic e-aa aa-${s.value}`}>
                <b>Aa</b>
              </span>
            ),
          }))}
          value={item.style}
          onChange={choice(ids, item.style, (style) => void upd({ style }))}
        />
      </Item>
      <Item>
        <Segmented
          value={item.anim_in}
          options={ways}
          onChange={choice(ids, item.anim_in, (anim_in) => void upd({ anim_in }))}
          ariaLabel="Appears with"
        />
      </Item>
      <Item>
        <Disclosure id="text">
          <TextTuning item={item} ids={ids} ways={ways} room={room} upd={(patch) => void upd(patch)} />
        </Disclosure>
        {ids.length < 2 && (
          <Btn
            kind="soft"
            title="More looks, textures and motions. The words, the place and the time stay."
            onClick={onFree}
          >
            Turn into the new text
          </Btn>
        )}
      </Item>
    </>
  );
}
