import { useCallback, useMemo } from "react";
import type { ClickFxSettings } from "../../../hud/settings/settings";
import type { EditOp } from "../../../shared/edit";
import { Item } from "../../controls/Controls";
import { CameraMoveInspector } from "../../inspectors/camera/CameraMoveInspector";
import { CaptionInspector } from "../../inspectors/caption/CaptionInspector";
import { LayoutInspector } from "../../inspectors/layout/LayoutInspector";
import { MaskInspector } from "../../inspectors/mask/MaskInspector";
import { coverWith, type CoverKind } from "../../inspectors/mask/maskModel";
import { SpotlightInspector } from "../../inspectors/spotlight/SpotlightInspector";
import { TextInspector } from "../../inspectors/text/TextInspector";
import { ClipInspector } from "../../inspectors/time/ClipInspector";
import { CutInspector } from "../../inspectors/time/CutInspector";
import { SpeedInspector } from "../../inspectors/time/SpeedInspector";
import { ZoomInspector } from "../../inspectors/zoom/ZoomInspector";
import type { Picked } from "../../model/selected";
import { blocksOf } from "../../timeline/model/blocks";
import { neighbours, room } from "../../timeline/model/place";
import type { ShellProps } from "../shellProps";
import { fanOut } from "./fanOut";
import "../../inspectors/items.css";

export function ItemPage({ p, picked }: { p: ShellProps; picked: Picked }) {
  const { doc, applyOp, dur, saveDocSettings } = p;
  const ids = p.picks.picks;
  const onApply = useCallback((op: EditOp) => applyOp(fanOut(op, ids)), [applyOp, ids]);
  const free = useMemo(() => {
    const blocks = ids.length === 1 ? blocksOf(doc, dur) : [];
    const own = blocks.find((b) => b.id === ids[0]);
    return own ? room(own, neighbours(own, blocks), dur) : null;
  }, [doc, dur, ids]);
  if (!picked.same)
    return (
      <Item>
        <p>Move, copy or delete them together. Pick one kind to change its settings.</p>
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
      return <TextInspector {...base} item={first.text} />;
    case "clip":
      return (
        <ClipInspector
          {...base}
          picked={hits.flatMap((h) => (h.kind === "clip" ? h.clip : []))}
          clips={doc.clips}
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
