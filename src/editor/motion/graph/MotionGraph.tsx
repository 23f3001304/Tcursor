import { useId } from "react";
import { GraphBead } from "./GraphBead";
import type { GraphInput, GraphRamp } from "./graphModel";
import { useGraphDrag } from "./useGraphDrag";
import type { GraphPatch } from "./graphEdits";
import "../motion.css";

const LANE_LABEL = { zoom: "Zoom", layout: "Layout", cam: "Camera move", text: "Text" } as const;
const HIT_R = 11;

export function MotionGraph({
  input,
  onCommit,
  retimeable = true,
}: {
  input: GraphInput;
  onCommit: (patch: GraphPatch) => void;
  retimeable?: boolean;
}) {
  const { model, selected, handlers, live } = useGraphDrag(input, onCommit, retimeable);
  const fill = useId();

  const keyNodes = (r: GraphRamp) =>
    (r.keys ?? []).map((k, n, all) => {
      const on = selected?.ramp === r.which && selected.key === n;
      const arms = [
        { side: "in" as const, x: k.inX, y: k.inY, shown: on && n > 0 && all[n - 1].mode === "b" },
        { side: "out" as const, x: k.outX, y: k.outY, shown: on && n < all.length - 1 && k.mode === "b" },
      ];
      const grab = handlers.key(r.which, n);
      return (
        <g key={n} className={on ? "e-mg-key on" : "e-mg-key"}>
          <circle className="e-mg-hit" cx={k.x} cy={k.y} r={HIT_R} onPointerDown={grab.onPointerDown} />
          <circle className="e-mg-dot" cx={k.x} cy={k.y} r={4.5} {...grab} />
          {arms.map(
            (a) =>
              a.shown && (
                <g key={a.side} {...handlers.handle(r.which, n, a.side)}>
                  <line className="e-mg-arm" x1={k.x} y1={k.y} x2={a.x} y2={a.y} />
                  <circle className="e-mg-hit" cx={a.x} cy={a.y} r={HIT_R - 2} />
                  <circle className="e-mg-h" cx={a.x} cy={a.y} r={3} />
                </g>
              ),
          )}
        </g>
      );
    });

  return (
    <svg
      {...handlers.svg}
      viewBox={`0 0 ${model.width} ${model.height}`}
      height={model.height}
      className={`e-mg e-mg-${input.lane}`}
      role="group"
      aria-label={`${LANE_LABEL[input.lane]} motion, drag a point to shape it`}
    >
      <title>Drag a point to shape the move. Double-click to add one.</title>
      <defs>
        <linearGradient id={fill} x1="0" y1="0" x2="0" y2="1">
          <stop className="e-mg-top" />
          <stop className="e-mg-low" offset="1" />
        </linearGradient>
      </defs>
      <line className="e-mg-rest" x1={0} x2={model.width} y1={model.restY} y2={model.restY} />
      {model.ghosts.map((d, i) => (
        <path key={`ghost-${i}`} className="e-mg-ghost" d={d} />
      ))}
      <path d={model.area} fill={`url(#${fill})`} />
      {model.hold && (
        <line className="e-mg-hold" x1={model.hold.x0} x2={model.hold.x1} y1={model.peakY} y2={model.peakY} />
      )}
      {model.ramps.map((r) => (
        <path key={`curve-${r.which}`} className="e-mg-curve" d={r.path} />
      ))}
      <GraphBead model={model} input={live} />
      {model.ramps.map((r) => (r.editable && r.keys ? <g key={`keys-${r.which}`}>{keyNodes(r)}</g> : null))}
    </svg>
  );
}
