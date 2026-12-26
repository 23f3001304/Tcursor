import { formatSpring } from "../../shared/math/spring";

const STIFFNESS = 140;
const LOOSEST = 0.05;
const critical = (stiffness: number, mass: number) => 2 * Math.sqrt(stiffness * mass);

export function bounceOf([stiffness, damping, mass]: readonly [number, number, number]): number {
  const loose = 1 - damping / critical(stiffness, mass);
  return Math.min(1, Math.max(0, loose / (1 - LOOSEST)));
}

export const springWith = (bounce: number): string =>
  formatSpring(STIFFNESS, (1 - bounce * (1 - LOOSEST)) * critical(STIFFNESS, 1));
