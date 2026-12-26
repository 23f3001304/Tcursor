import type { CSSProperties } from "react";
import type { ArrThumb, ThumbBox } from "../../timeline/model/arrThumb";

const place = (b: ThumbBox): CSSProperties => ({
  left: `${b.x}%`,
  top: `${b.y}%`,
  width: `${b.w}%`,
  height: `${b.h}%`,
});

export function LayoutPicture({ boxes }: { boxes: ArrThumb }) {
  return (
    <span className="e-mini" aria-hidden="true">
      {boxes.screen && <i className="mini-scr" style={place(boxes.screen)} />}
      {boxes.cam && <i className="mini-cam" style={place(boxes.cam)} />}
    </span>
  );
}
