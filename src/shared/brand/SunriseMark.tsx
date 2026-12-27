import { useEffect, useRef, useState } from "react";
import { useReducedMotion } from "../wave/ui/useReducedMotion";
import { play, type Player, type Scene } from "./sunrise";

const ROOM = 1.5;

export function SunriseMark({
  size = 96,
  scene = "idle",
  done = 1,
  hops = false,
}: {
  size?: number;
  scene?: Scene;
  done?: number;
  hops?: boolean;
}) {
  const still = useReducedMotion();
  const host = useRef<HTMLDivElement>(null);
  const player = useRef<Player | null>(null);
  const [plain, setPlain] = useState(false);
  const wide = Math.round(size * ROOM);

  useEffect(() => {
    const canvas = document.createElement("canvas");
    canvas.width = canvas.height = Math.round(wide * Math.max(1, window.devicePixelRatio));
    canvas.style.cssText = "position:absolute;inset:0;width:100%;height:100%";
    const made = play(canvas, { view: ROOM, still });
    player.current = made;
    setPlain(!made);
    if (!made) return;
    host.current?.append(canvas);
    return () => {
      made.stop();
      canvas.remove();
      player.current = null;
    };
  }, [wide, still]);
  useEffect(() => player.current?.show(scene, done), [scene, done, wide, still]);
  useEffect(() => {
    if (hops) player.current?.hop();
  }, [hops, wide, still]);

  return (
    <div
      ref={host}
      aria-hidden
      style={{ position: "relative", width: wide, height: wide, margin: (size - wide) / 2, flex: "none" }}
    >
      {plain && (
        <img src="/brand/tcursor-icon.png" alt="" style={{ width: size, margin: (wide - size) / 2 }} />
      )}
    </div>
  );
}
