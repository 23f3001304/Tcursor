import { useCallback, useMemo } from "react";
import type { ClickFxSettings } from "../../../hud/settings/settings";
import type { EditOp } from "../../../shared/edit";
import { isMade } from "../../../shared/made/made";
import { getSettings } from "../../../shared/ipc";
import { Item, toHex } from "../../controls/Controls";
import { CameraMoveInspector } from "../../inspectors/camera/CameraMoveInspector";
import { CaptionInspector } from "../../inspectors/caption/CaptionInspector";
import { FreeTextInspector } from "../../inspectors/free/FreeTextInspector";
import { GraphicInspector } from "../../inspectors/graphic/GraphicInspector";
import { LayoutInspector } from "../../inspectors/layout/LayoutInspector";
import { LookInspector } from "../../inspectors/look/LookInspector";
import { MadeInspector } from "../../inspectors/made/MadeInspector";
import { MaskInspector } from "../../inspectors/mask/MaskInspector";
import { coverWith, type CoverKind } from "../../inspectors/mask/maskModel";
import { MusicInspector } from "../../inspectors/sound/MusicInspector";
import { SoundInspector } from "../../inspectors/sound/SoundInspector";
import { SpotlightInspector } from "../../inspectors/spotlight/SpotlightInspector";
import { TextInspector } from "../../inspectors/text/TextInspector";
import { ClipInspector } from "../../inspectors/time/ClipInspector";
import { SceneInspector } from "../../inspectors/time/SceneInspector";
import { CutInspector } from "../../inspectors/time/CutInspector";
import { SpeedInspector } from "../../inspectors/time/SpeedInspector";
import { ZoomInspector } from "../../inspectors/zoom/ZoomInspector";
import { isFree } from "../../model/freeText";
import { isGraphic } from "../../model/graphic";
import type { Picked } from "../../model/selected";
import { useStills } from "../../panels/effects/gallery/ThingArt";
import { blocksOf } from "../../timeline/model/blocks";
import { neighbours, room } from "../../timeline/model/place";
import type { ShellProps } from "../shellProps";
import { fanOut } from "./fanOut";
import { PickList } from "./PickList";
import "../../inspectors/items.css";

// Some older styles take their colour from the settings, which a free text does not know.
async function toFree(p: ShellProps, id: string) {
  const app = await getSettings().catch(() => null);
  const tone = app && { tone: toHex(app.ui.accent) };
  await p.edits.addRun({ op: "text_to_free", id, ...tone });
}

export function ItemPage({ p, picked }: { p: ShellProps; picked: Picked }) {
  const { doc, applyOp, dur, saveDocSettings } = p;
  const ids = p.picks.picks;
  const onApply = useCallback((op: EditOp) => applyOp(fanOut(op, ids)), [applyOp, ids]);
  const free = useMemo(() => {
    const blocks = ids.length === 1 ? blocksOf(doc, dur) : [];
    const own = blocks.find((b) => b.id === ids[0]);
    return own ? room(own, neighbours(own, blocks), dur) : null;
  }, [doc, dur, ids]);
  const pics = useStills(p);
  if (!picked.same)
    return (
      <Item>
        <p>Move, copy or delete them together, or pick one to change it.</p>
        <PickList hits={picked.hits} onPick={(id) => p.picks.pick([id])} />
      </Item>
    );
  const base = { ids, room: free, onApply };
  const fx = doc.settings.clickfx;
  const onFx = (patch: Partial<ClickFxSettings>) =>
    saveDocSettings({ ...doc.settings, clickfx: { ...fx, ...patch } });
  const onCover = (kind: CoverKind) => {
    const masks = doc.effects.filter((e) => ids.includes(e.id));
    const swap = coverWith(kind, masks, doc.effects);
    void applyOp(swap.op).then((next) => next && p.picks.pick(swap.ids, p.picks.from));
  };
  const { first, hits } = picked;
  switch (first.kind) {
    case "zoom":
      return (
        <ZoomInspector
          {...base}
          zoom={first.zoom}
          zooms={doc.zooms}
          aimMode={p.aimMode}
          moveMode={p.moveMode}
          onAimMode={p.setAimOn}
          timeMsRef={p.timeMsRef}
          onSeek={p.onSeek}
          hasWebcam={p.hasWebcam}
        />
      );
    case "fx":
      return (
        <SpotlightInspector {...base} effect={first.effect} fx={fx} onFx={onFx} hasWebcam={p.hasWebcam} />
      );
    case "mask":
      return <MaskInspector {...base} effect={first.effect} usualDim={fx.spotlight_dim} onCover={onCover} />;
    case "look": {
      if (isFree(first.look))
        return (
          <FreeTextInspector
            {...base}
            key={first.look.id}
            look={first.look}
            edits={p.edits.looks}
            plan={p.plan}
            pics={pics}
            now={() => p.timeMsRef.current}
            onRemove={() => void p.edits.remove()}
          />
        );
      if (isGraphic(first.look))
        return (
          <GraphicInspector
            {...base}
            key={first.look.id}
            look={first.look}
            edits={p.edits.looks}
            onRemove={() => void p.edits.remove()}
          />
        );
      const page = {
        ...base,
        look: first.look,
        looks: doc.looks,
        edits: p.edits.looks,
        thumbs: p.thumbs,
        dur: p.filmed,
        now: () => p.timeMsRef.current,
        mid: () => p.edits.looks.boxAt(p.timeMsRef.current),
        onSeek: p.onSeek,
        onRemove: () => void p.edits.remove(),
      };
      if (!isMade(first.look.look)) return <LookInspector key={first.look.id} {...page} />;
      return (
        <MadeInspector
          key={first.look.id}
          {...page}
          picked={hits.flatMap((h) => (h.kind === "look" ? h.look : []))}
          plan={p.plan}
          pics={pics}
        />
      );
    }
    case "sound":
      return (
        <SoundInspector
          {...base}
          key={first.sound.id}
          sound={first.sound}
          volume={p.volume / 100}
          playing={p.playing}
          onRemove={() => void p.edits.remove()}
        />
      );
    case "music":
      return (
        <MusicInspector
          {...base}
          sound={first.sound}
          now={() => p.timeMsRef.current}
          onRemove={() => void p.edits.remove()}
        />
      );
    case "layout":
      return (
        <LayoutInspector
          {...base}
          seg={first.layout}
          segs={doc.layout}
          presets={p.layoutPresets}
          arrangeOn={p.arrangeOn}
          onArrange={p.onArrange}
        />
      );
    case "cam":
      return <CameraMoveInspector {...base} move={first.move} moves={doc.camera_moves} dur={dur} />;
    case "cut":
      return <CutInspector {...base} cuts={hits.flatMap((h) => (h.kind === "cut" ? h.cut : []))} />;
    case "speed":
      return <SpeedInspector {...base} spans={hits.flatMap((h) => (h.kind === "speed" ? h.speed : []))} />;
    case "text":
      return <TextInspector {...base} item={first.text} onFree={() => void toFree(p, first.text.id)} />;
    case "clip":
      return first.scene && hits.length === 1 ? (
        <SceneInspector {...base} scene={first.clip} clips={doc.clips} map={p.map} />
      ) : (
        <ClipInspector
          {...base}
          picked={hits.flatMap((h) => (h.kind === "clip" ? h.clip : []))}
          clips={doc.clips}
          looks={doc.looks}
          map={p.map}
        />
      );
    case "caption":
      return (
        <CaptionInspector
          {...base}
          caption={first.caption}
          captions={doc.captions}
          onAll={() => p.picks.openSection("captions")}
        />
      );
  }
}
