import type { Pose } from "./poses";

export interface Glide {
  follow(aim: Pose, dt: number): void;
  push(speed: number): void;
  pose(aim: Pose): Pose;
}

const STIFF = 60;
const DAMP = 11;
const STEP = 1 / 240;

export function glide(from: Pose): Glide {
  let y = from.sun[1];
  let r = from.sunR;
  let dawn = from.dawn;
  let vy = 0;
  let vr = 0;
  return {
    follow(aim, dt) {
      for (let left = dt; left > 0; left -= STEP) {
        const step = Math.min(STEP, left);
        vy += ((aim.sun[1] - y) * STIFF - vy * DAMP) * step;
        vr += ((aim.sunR - r) * STIFF - vr * DAMP) * step;
        y += vy * step;
        r += vr * step;
      }
      dawn += (aim.dawn - dawn) * (1 - Math.exp(-3 * dt));
    },
    push(speed) {
      vy += speed;
    },
    pose: (aim) => ({
      ...aim,
      sun: [aim.sun[0], y],
      sunR: r,
      dawn,
      turn: Math.PI / 2,
      stretch: Math.min(0.25, Math.abs(vy) * 0.08),
    }),
  };
}
