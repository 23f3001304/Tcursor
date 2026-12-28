import type { Clip } from "../../../shared/edit";
import { LONGEST_SCENE_MS, SHORTEST_SCENE_MS } from "../../../shared/math/scenes";
import type { TimeMap } from "../../../shared/math/remap";
import { Item, Picker, Slider } from "../../controls/Controls";
import { clock } from "../../util/clock";
import type { ItemProps } from "../parts/item";
import { Seconds } from "../parts/Seconds";
import { blendCeiling, playsAt } from "./timeModel";

// The slider reaches this far. A longer scene is pulled on the timeline.
const USUAL_LONGEST_S = 20;

export function SceneInspector({
  scene,
  clips,
  map,
  onApply,
}: Pick<ItemProps, "onApply"> & { scene: Clip; clips: readonly Clip[]; map: TimeMap }) {
  const at = clips.findIndex((c) => c.id === scene.id);
  const most = blendCeiling(map, at);
  const [from, to] = playsAt(map, at);
  const long = (scene.src_out_ms - scene.src_in_ms) / 1000;
  return (
    <Item>
      <p>
        A scene has no recording. Your background shows, and whatever text, graphics and effects you put on
        it.
      </p>
      <Slider
        min={SHORTEST_SCENE_MS / 1000}
        max={Math.min(LONGEST_SCENE_MS / 1000, Math.max(USUAL_LONGEST_S, long))}
        step={0.1}
        value={long}
        onChange={(s) =>
          void onApply({
            op: "update_clip",
            id: scene.id,
            src_out_ms: scene.src_in_ms + Math.round(s * 1000),
          })
        }
        label="Length"
        formatValue={(v) => `${v.toFixed(1)} s`}
      />
      {at > 0 && (
        <Seconds
          label="Let the window fade out"
          max={most}
          ms={Math.min(scene.transition_in_ms, most)}
          onChange={(transition_in_ms) => void onApply({ op: "update_clip", id: scene.id, transition_in_ms })}
        />
      )}
      {clips.length > 1 && (
        <Picker
          value={String(at)}
          options={clips.map((_, i) => ({ value: String(i), label: `Part ${i + 1} of ${clips.length}` }))}
          onChange={(v) => void onApply({ op: "move_clip", id: scene.id, to_index: Number(v) })}
          ariaLabel="Place in the video"
        />
      )}
      <p>
        Plays from {clock(from)} to {clock(to)} in your video.
      </p>
    </Item>
  );
}
