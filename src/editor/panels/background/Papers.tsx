import { useEffect, useMemo, useState } from "react";
import type { BackgroundSettings } from "../../../hud/settings/settings";
import { backgroundThumbs, type BackgroundThumb } from "../../../shared/ipc";
import { Segmented, Shelf, type ShelfOption } from "../../controls/Controls";
import { COLOURS } from "./backgroundPresets";
import { GradientPapers } from "./GradientPapers";
import { ColourPapers } from "./ColourPapers";
import { OwnPicture } from "./OwnPicture";
import { useOwnPicture } from "./useOwnPicture";

type Kind = "wallpaper" | "colour" | "gradient";

const KINDS: { value: Kind; label: string }[] = [
  { value: "wallpaper", label: "Wallpaper" },
  { value: "colour", label: "Colour" },
  { value: "gradient", label: "Gradient" },
];

export const PAPERS_SHOWN = COLOURS.length;
export const CLASSIC_CSS = "linear-gradient(135deg, rgb(36 41 56), rgb(88 64 111))";

export const kindOf = (bg: BackgroundSettings): Kind =>
  bg.kind === "solid" ? "colour" : bg.kind === "gradient" ? "gradient" : "wallpaper";

export const Pic = ({ t }: { t: BackgroundThumb }) => (
  <span
    className="e-card-pic"
    style={t.png_base64 ? { backgroundImage: `url(data:image/png;base64,${t.png_base64})` } : undefined}
  />
);

export function wallpaperOptions(thumbs: BackgroundThumb[]): ShelfOption[] {
  const meshes = thumbs.filter((t) => t.kind === "mesh");
  const classic = {
    value: "",
    label: "Classic",
    group: meshes[0]?.group ?? "Classic",
    art: <span className="e-card-pic" style={{ background: CLASSIC_CSS }} />,
  };
  return [
    classic,
    ...meshes.map((t) => ({ value: t.id, label: t.name, group: t.group, art: <Pic t={t} /> })),
  ];
}

export function spreadFirst(options: ShelfOption[], count: number): ShelfOption[] {
  const lead: ShelfOption[] = [];
  for (let round = 0; lead.length < Math.min(count, options.length); round++)
    for (const name of new Set(options.map((o) => o.group))) {
      const o = options.filter((x) => x.group === name)[round];
      if (o && lead.length < count) lead.push(o);
    }
  return [...lead, ...options.filter((o) => !lead.includes(o))];
}

export function Papers({
  folder,
  bg,
  setBg,
}: {
  folder: string;
  bg: BackgroundSettings;
  setBg: (patch: Partial<BackgroundSettings>) => void;
}) {
  const [kind, setKind] = useState<Kind>(() => kindOf(bg));
  const [thumbs, setThumbs] = useState<BackgroundThumb[] | null>(null);
  const own = useOwnPicture(folder, bg, setBg);
  useEffect(() => {
    let live = true;
    const land = (t: BackgroundThumb[]) => live && setThumbs(t);
    backgroundThumbs()
      .then(land)
      .catch(() => land([]));
    return () => {
      live = false;
    };
  }, []);
  const papers = useMemo(() => thumbs && spreadFirst(wallpaperOptions(thumbs), PAPERS_SHOWN), [thumbs]);
  return (
    <>
      <Segmented value={kind} options={KINDS} onChange={setKind} ariaLabel="Kind of background" />
      {kind === "wallpaper" && (
        <>
          {papers ? (
            <Shelf
              label="Wallpaper"
              many="wallpapers"
              bare
              count={PAPERS_SHOWN}
              options={papers}
              value={bg.kind === "mesh" ? (bg.mesh ?? "") : null}
              onChange={(mesh) => setBg({ kind: "mesh", mesh })}
              tail={<OwnPicture own={own} on={bg.kind === "image" || bg.kind === "video"} />}
            />
          ) : (
            <div className="e-cards bare e-wait" aria-busy="true" aria-label="Loading the wallpapers">
              {Array.from({ length: PAPERS_SHOWN + 1 }, (_, i) => (
                <span key={i} className="e-card-art" />
              ))}
            </div>
          )}
          {own.error && (
            <p className="e-err" role="alert">
              {own.error}
            </p>
          )}
        </>
      )}
      {kind === "colour" && <ColourPapers bg={bg} setBg={setBg} />}
      {kind === "gradient" && <GradientPapers bg={bg} thumbs={thumbs ?? []} setBg={setBg} />}
    </>
  );
}
