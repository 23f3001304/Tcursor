import { useGlyphFit } from "./useGlyphFit";

const FACE = 34;

export function PackFace({ src }: { src: string }) {
  const fit = useGlyphFit(src, FACE, 24, 26);
  return (
    <span className="e-pack-face" style={{ width: FACE, height: FACE }}>
      {src && <img src={src} alt="" draggable={false} style={fit} />}
    </span>
  );
}
