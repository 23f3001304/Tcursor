export type Point = [number, number];

export interface Pose {
  sun: Point;
  sunR: number;
  turn: number;
  stretch: number;
  loose: number;
  skin: [number, number, number];
  jelly: Point;
  morph: number;
  grown: number;
  tilt: number;
  wob: number;
  dawn: number;
  flow: number;
  cols: number[];
  rise: number[];
  splash: number;
  splashAt: Point;
  beat: number;
}

export const OPENING = 4.4;
export const HOP = 1.6;
const LEAP = 1;
const DIVE = 1.95;
const RISE = 2.45;
export const RIPPLES = [DIVE, RISE + 0.45];

export interface Home {
  x: number;
  y: number;
  r: number;
  from?: number;
}

const HOME: Home = { x: 0, y: 0, r: 0.58 };
const DOT: Point = [-0.74, 0];
const DOT_R = 0.135;
const HIDDEN = -2.5;

const clamp = (v: number) => Math.max(0, Math.min(1, v));
const mix = (a: number, b: number, t: number) => a + (b - a) * t;
const part = (t: number, from: number, to: number) => clamp((t - from) / (to - from));
const smooth = (t: number, from: number, to: number) => {
  const x = part(t, from, to);
  return x * x * (3 - 2 * x);
};
const slowDown = (t: number, from: number, to: number) => 1 - (1 - part(t, from, to)) ** 3;
const overshoot = (t: number, from: number, to: number) => {
  const x = part(t, from, to) - 1;
  return 1 + 2.7 * x ** 3 + 1.7 * x ** 2;
};
const wobble = (t: number, from: number) =>
  t < from ? 0 : Math.exp(-5 * (t - from)) * Math.sin(15 * (t - from));

export function rest(home = HOME): Pose {
  return {
    sun: [home.x, home.y],
    sunR: home.r,
    turn: 0,
    stretch: 0,
    loose: 0,
    skin: [0, 0, -9],
    jelly: [1, 1],
    morph: 1,
    grown: 0,
    tilt: 0.34,
    wob: 0,
    dawn: 1,
    flow: 1,
    cols: [1, 1, 1, 1, 1],
    rise: [0, 0, 0, 0, 0, 0],
    splash: -1,
    splashAt: [0, 0],
    beat: 0,
  };
}

export function progress(done: number, home = HOME): Pose {
  const p = clamp(done);
  return {
    ...rest(home),
    dawn: smooth(p, 0.1, 1),
    sun: [home.x, mix(home.from ?? -0.1 - home.r, home.y, p)],
  };
}

export function hop(t: number, home = HOME): Pose {
  if (t < 0 || t >= HOP) return rest(home);
  const crouch = Math.sin(part(t, 0, 0.16) * Math.PI);
  const air = part(t, 0.12, 0.62);
  const land = wobble(t, 0.62);
  return {
    ...rest(home),
    sun: [
      home.x,
      home.y + Math.min(0.36, 1 - home.y - home.r) * 4 * air * (1 - air) - 0.05 * crouch - 0.1 * land,
    ],
    turn: Math.PI / 2,
    stretch: air > 0 && air < 1 ? 0.16 * Math.abs(1 - 2 * air) : -0.1 * crouch - 0.12 * land,
    loose: 1,
    jelly: [1 + 0.035 * land, 1 - 0.035 * land],
    splash: t > 0.62 ? t - 0.62 : -1,
    splashAt: [home.x, home.y + 0.02],
    beat: t,
  };
}

function leap(t: number): Pick<Pose, "sun" | "turn" | "stretch" | "skin"> {
  const u = part(t, LEAP, DIVE);
  const speed = 3.52 - 7.74 * u;
  const sun: Point = [mix(DOT[0], 0, u), 3.52 * u - 3.87 * u * u];
  const pull = Math.min(1, u * 2.4);
  return {
    sun,
    turn: Math.atan2(speed, -DOT[0]),
    stretch: 0.42 * Math.min(1, Math.abs(speed) / 3),
    skin: [mix(DOT[0], sun[0], pull * 0.8), sun[1] * 0.75, mix(0.2, -0.75, u * 1.9)],
  };
}

function dotAt(t: number, home: Home): Pick<Pose, "sun" | "turn" | "stretch" | "skin"> {
  const skin: Pose["skin"] = [0, 0, -9];
  if (t < LEAP) {
    const crouch = smooth(t, 0.68, 0.9) * (1 - smooth(t, 0.93, LEAP));
    return { sun: [DOT[0], -0.05 * crouch], turn: 0, stretch: 0.42 * crouch, skin };
  }
  if (t < DIVE) return leap(t);
  if (t < RISE)
    return {
      sun: [mix(0, home.x, smooth(t, DIVE + 0.2, RISE)), mix(-0.35, -1, slowDown(t, DIVE, RISE))],
      turn: Math.PI / 2,
      stretch: 0.3,
      skin,
    };
  const settle = wobble(t, RISE + 0.35);
  const up = overshoot(t, RISE, RISE + 0.75);
  return {
    sun: [home.x, mix(-1, home.y, up)],
    turn: Math.PI / 2,
    stretch: 0.3 * (1 - smooth(t, RISE, RISE + 0.4)) - 0.16 * settle,
    skin,
  };
}

export function opening(t: number, home = HOME, day = 1): Pose {
  if (t >= OPENING) return { ...rest(home), dawn: day };
  const size = t < 0.5 ? overshoot(t, 0, 0.5) : 1;
  const beat =
    1 + 0.12 * Math.max(0, Math.sin((t - 0.3) * 11)) * part(t, 0.3, 0.4) * (1 - part(t, 0.62, 0.7));
  const shake = 0.1 * -wobble(t, 1.38) + 0.09 * wobble(t, DIVE) - 0.06 * wobble(t, RISE + 0.3);
  const kick = 0.12 * wobble(t, LEAP);
  const grow =
    t < RISE ? mix(DOT_R, 0.27, smooth(t, LEAP, DIVE)) : mix(0.27, home.r, slowDown(t, RISE, RISE + 0.6));
  const sea = (from: number) => HIDDEN * (1 - slowDown(t, from, from + 0.75));
  return {
    ...rest(home),
    ...dotAt(t, home),
    sunR: grow * beat,
    loose: t < RISE + 0.9 ? 1 : 0,
    jelly: [size * (1 + shake + kick), size * (1 - shake - kick)],
    morph: smooth(t, 1.08, 1.5),
    wob: 0.075 * smooth(t, 1.0, 1.25) * (1 - smooth(t, 1.4, 2.1)),
    dawn: day * smooth(t, RISE, RISE + 0.95),
    flow: smooth(t, 1.6, 2.05),
    cols: [0, 1, 2, 3, 4].map((i) => overshoot(t, 1.12 + 0.04 * i, 1.56 + 0.04 * i)),
    rise: [sea(2.5), sea(2.58), sea(1.72), sea(1.62), sea(1.52), mix(0.62, 0, smooth(t, 1.75, 2.35))],
    splash: t > DIVE ? t - DIVE : -1,
    splashAt: [0, -0.3],
    beat: t,
  };
}
