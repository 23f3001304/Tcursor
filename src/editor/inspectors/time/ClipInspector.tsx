import type { Clip, Look } from "../../../shared/edit";
import { titleOf } from "../../../shared/looks/look";
import type { TimeMap } from "../../../shared/math/remap";
import { Disclosure, Item, Picker } from "../../controls/Controls";
import { cutAt } from "../../timeline/model/joins";
import { clock } from "../../util/clock";
import type { ItemProps, PatchOf } from "../parts/item";
import { Seconds } from "../parts/Seconds";
import { Times } from "../parts/Times";
import { blendCeiling, playsAt } from "./timeModel";

export function ClipInspector({
  picked,
  clips,
  map,
  looks = [],
  room,
  onApply,
}: ItemProps & { picked: readonly Clip[]; clips: readonly Clip[]; map: TimeMap; looks?: readonly Look[] }) {
  const one = picked.length < 2;
  const clip = picked.find((c) => c.id !== clips[0]?.id) ?? picked[0];
  const at = clips.findIndex((c) => c.id === clip.id);
  const most = blendCeiling(map, at);
  const [from, to] = playsAt(map, at);
  const change = one && at > 0 && cutAt(looks, clip.src_in_ms);
  const upd = (patch: PatchOf<"update_clip">) => void onApply({ op: "update_clip", id: clip.id, ...patch });
  return (
    <>
      <Item>
        {change ? (
          <p>{titleOf(change)} changes over to this clip.</p>
        ) : at > 0 ? (
          <Seconds
            label="Blend in"
            max={most}
            ms={Math.min(clip.transition_in_ms, most)}
            onChange={(transition_in_ms) => upd({ transition_in_ms })}
          />
        ) : (
          <p>This clip opens the video, so nothing blends into it.</p>
        )}
        {one && (
          <p>
            Plays from {clock(from)} to {clock(to)} in your video.
          </p>
        )}
      </Item>
      {one && (
        <Item>
          <Disclosure id="clip">
            {clips.length > 1 && (
              <Picker
                value={String(at)}
                options={clips.map((_, i) => ({
                  value: String(i),
                  label: `Clip ${i + 1} of ${clips.length}`,
                }))}
                onChange={(v) => void onApply({ op: "move_clip", id: clip.id, to_index: Number(v) })}
                ariaLabel="Place in the video"
              />
            )}
            <Times
              s={clip.src_in_ms}
              e={clip.src_out_ms}
              room={room}
              onStart={(src_in_ms) => upd({ src_in_ms })}
              onEnd={(src_out_ms) => upd({ src_out_ms })}
            />
          </Disclosure>
        </Item>
      )}
    </>
  );
}
