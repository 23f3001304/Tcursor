import type { PointerEvent, ReactNode } from "react";
import { PagePane } from "../PagePane";
import { Rail } from "./Rail";
import { Slab } from "./Slab";
import { SECTIONS, type Section } from "./sections";
import "./side.css";

const RAIL_W = 96;

export function Sidebar({
  section,
  hasWebcam,
  wallpaper,
  shut,
  openSection,
  grip,
  children,
}: {
  section: Section;
  hasWebcam: boolean;
  wallpaper: string;
  shut: boolean;
  openSection: (id: Section) => void;
  grip: { onPointerDown: (e: PointerEvent<HTMLElement>) => void; onDoubleClick: () => void };
  children: ReactNode;
}) {
  return (
    <aside className={shut ? "e-side shut" : "e-side"} aria-label="Tools">
      <Slab railWidth={RAIL_W} />
      <Rail section={section} hasWebcam={hasWebcam} wallpaper={wallpaper} openSection={openSection} />
      {!shut && (
        <>
          <PagePane drag id={section} title={SECTIONS.find((s) => s.id === section)!.label}>
            {children}
          </PagePane>
          <div
            className="e-side-edge"
            role="separator"
            aria-orientation="vertical"
            title="Drag to change the width"
            {...grip}
          />
        </>
      )}
    </aside>
  );
}
