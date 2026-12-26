import { useMemo, useRef, type CSSProperties, type ReactNode } from "react";
import { MotionConfig } from "motion/react";
import { MenuHost } from "../menu/MenuHost";
import { ResizeEdges } from "../controls/surfaces/ResizeEdges";
import { AddBox } from "../timeline/add/AddBox";
import { blocksOf } from "../timeline/model/blocks";
import { naturalTall } from "../timeline/model/tracks";
import { Backdrop } from "./Backdrop";
import { GlyphDefs } from "./glyphs/Glyph";
import { ItemPanel } from "./item/ItemPanel";
import { SectionPage } from "./side/SectionPage";
import { shownSection } from "./side/sections";
import { Sidebar } from "./side/Sidebar";
import { ShellStage } from "./ShellStage";
import { useFrameSize } from "./frameSize";
import { useNarrow } from "./useNarrow";
import { useSmallPicture } from "./useSmallPicture";
import type { ShellProps } from "./shellProps";
import "./shell.css";

export function EditorShell({
  p,
  top,
  low,
  children,
}: {
  p: ShellProps;
  top: ReactNode;
  low: (grip: ReturnType<typeof useFrameSize>["tracksGrip"]) => ReactNode;
  children?: ReactNode;
}) {
  const { vars, sideGrip, tracksGrip } = useFrameSize();
  const { doc, dur, sound, hasWebcam } = p;
  const [mic, system] = [!!sound.mic, !!sound.system];
  const first = useRef(doc).current;
  const fit = useMemo(
    () => naturalTall(blocksOf(first, dur), { mic, system, webcam: hasWebcam }),
    [first, dur, mic, system, hasWebcam],
  );
  const picture = useSmallPicture(p.bg.url);
  const wallpaper = picture && `url("${picture}")`;
  const narrow = useNarrow();
  const { onItem, openSection, pick } = p.picks;
  const section = shownSection(p.picks.section, p.hasWebcam);
  return (
    <MotionConfig reducedMotion="user">
      <div
        className="editor"
        style={{ ...vars, "--e-tracks-fit": `${fit}px`, "--e-picture": wallpaper || "none" } as CSSProperties}
      >
        <GlyphDefs />
        <Backdrop url={picture} />
        <MenuHost>
          <div className={onItem ? (narrow ? "e-app item narrow" : "e-app item") : "e-app"}>
            {top}
            <Sidebar
              section={section}
              hasWebcam={p.hasWebcam}
              wallpaper={wallpaper}
              shut={narrow && onItem}
              openSection={(id) => {
                if (narrow && onItem) pick([]);
                openSection(id);
              }}
              grip={sideGrip}
            >
              <SectionPage p={p} section={section} wallpaper={wallpaper} />
            </Sidebar>
            <div className="e-mid">
              <ShellStage p={p} />
              <ItemPanel p={p} atOnce={narrow} />
            </div>
            <div className="e-low">{low(tracksGrip)}</div>
          </div>
          <AddBox p={p} />
          {children}
        </MenuHost>
        <ResizeEdges />
      </div>
    </MotionConfig>
  );
}
