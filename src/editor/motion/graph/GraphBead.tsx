import { useEffect, useRef } from "react";
import { useTimeStore } from "../../model/timeStore";
import { pointAt } from "./graphCoords";
import type { GraphInput, GraphModel } from "./graphModel";

export function GraphBead({ model, input }: { model: GraphModel; input: GraphInput }) {
  const dot = useRef<SVGCircleElement>(null);
  const time = useTimeStore();
  useEffect(() => {
    const place = () => {
      const at = pointAt(model, input, time.get());
      dot.current?.setAttribute("visibility", at ? "visible" : "hidden");
      if (!at) return;
      dot.current?.setAttribute("cx", String(at[0]));
      dot.current?.setAttribute("cy", String(at[1]));
    };
    place();
    return time.subscribe(place);
  }, [model, input, time]);
  return <circle ref={dot} className="e-mg-bead" r={4} visibility="hidden" />;
}
