import type { ReactNode } from "react";
import { createPortal } from "react-dom";
import type { Thing } from "../model/things";
import type { Carry } from "./useCarry";
import "./add.css";

export const Pulled = ({ carry, art }: { carry: Carry; art: (t: Thing) => ReactNode }) =>
  carry.pulled &&
  createPortal(
    <div ref={carry.chip} className="e-chipart" style={{ opacity: 0 }}>
      {art(carry.pulled)}
    </div>,
    document.querySelector(".editor") ?? document.body,
  );
