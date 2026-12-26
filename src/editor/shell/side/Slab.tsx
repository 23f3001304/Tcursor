import { useEffect, useRef } from "react";
import { useReducedMotion } from "motion/react";
import { slabPath, springTo, type Lead } from "./slabPath";

const FAST = 560;
const SLOW = 210;

export function Slab({ railWidth }: { railWidth: number }) {
  const svg = useRef<SVGSVGElement>(null);
  const still = useReducedMotion();
  useEffect(() => {
    const el = svg.current!;
    const host = el.parentElement!;
    const path = el.firstElementChild!;
    let raf = 0;
    let last = 0;
    let top: Lead = { at: -1, v: 0 };
    let bottom: Lead = { at: -1, v: 0 };
    let was = "";
    const tick = (now: number) => {
      raf = requestAnimationFrame(tick);
      const dt = Math.min(1 / 30, (now - last) / 1000 || 0) / 2;
      last = now;
      const on = host.querySelector<HTMLElement>(".e-rail [aria-current=true]");
      if (!on) return;
      const t = on.offsetTop - (on.closest(".e-rail")?.scrollTop ?? 0);
      const b = t + on.offsetHeight;
      if (top.at < 0 || still) {
        top = { at: t, v: 0 };
        bottom = { at: b, v: 0 };
      }
      const down = t > top.at;
      for (let i = 0; i < 2; i++) {
        top = springTo(top, t, down ? SLOW : FAST, dt);
        bottom = springTo(bottom, b, down ? FAST : SLOW, dt);
      }
      const d = slabPath(host.clientWidth, host.clientHeight, railWidth, top.at, bottom.at);
      if (d !== was) {
        was = d;
        path.setAttribute("d", d);
      }
    };
    raf = requestAnimationFrame(tick);
    return () => cancelAnimationFrame(raf);
  }, [railWidth, still]);
  return (
    <svg ref={svg} className="e-slab" aria-hidden>
      <path fill="url(#e-slab-fill)" stroke="url(#e-slab-edge)" />
    </svg>
  );
}
