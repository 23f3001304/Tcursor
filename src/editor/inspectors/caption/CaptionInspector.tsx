import type { Caption } from "../../../shared/edit";
import { Btn, Item } from "../../controls/Controls";
import { useTimeOf, useTimeStore } from "../../model/timeStore";
import { applyEach, type ItemProps } from "../parts/item";
import { Times } from "../parts/Times";
import { Words } from "../text/fields/Words";
import { insideSpan, nextCaption, splitPoints } from "./captionEdit";

export function CaptionInspector({
  caption,
  captions,
  onAll,
  ids,
  room,
  onApply,
}: ItemProps & { caption: Caption; captions: Caption[]; onAll: () => void }) {
  const time = useTimeStore();
  const here = useTimeOf((ms) => insideSpan(caption, ms));
  const { id } = caption;
  const split = (at_ms: number) => void onApply({ op: "split_caption", id, at_ms });
  const points = splitPoints(caption);
  const one = ids.length < 2;
  return (
    <>
      {one && (
        <Item>
          <Words
            key={id}
            name="Words"
            rows={3}
            value={caption.text}
            onChange={(text) => onApply({ op: "update_caption", id, text })}
          />
          <Times
            s={caption.start_ms}
            e={caption.end_ms}
            room={room}
            onStart={(start_ms) => void onApply({ op: "update_caption", id, start_ms })}
            onEnd={(end_ms) => void onApply({ op: "update_caption", id, end_ms })}
          />
        </Item>
      )}
      {one && (
        <Item>
          {points.length > 0 && (
            <>
              <h3>Split before a word</h3>
              <div className="e-words" role="group" aria-label="Split before a word">
                {points.map((q) => (
                  <button key={q.atMs} type="button" onClick={() => split(q.atMs)}>
                    {q.label}
                  </button>
                ))}
              </div>
            </>
          )}
          <Btn kind="soft" disabled={!here} onClick={() => split(Math.round(time.get()))}>
            Split at the playhead
          </Btn>
          <Btn
            kind="soft"
            disabled={!nextCaption(captions, id)}
            onClick={() => void onApply({ op: "merge_captions", id })}
          >
            Join with the next one
          </Btn>
        </Item>
      )}
      <Item>
        {!one && (
          <Btn kind="soft" onClick={() => applyEach(ids, onApply, (q) => [{ op: "remove_caption", id: q }])}>
            Delete these captions
          </Btn>
        )}
        <Btn kind="soft" onClick={onAll}>
          Look and all captions
        </Btn>
      </Item>
    </>
  );
}
