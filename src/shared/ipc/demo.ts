import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";

export type Act = "open" | "wait" | "click" | "type" | "press" | "scroll" | "hover" | "drag" | "moment";

export interface DemoStep {
  do: Act;
  on?: string;
  text?: string;
  secs?: number;
  by?: [number, number];
  sees?: string;
}

// `at` is an address, or the id of an open window as the list of targets gives it.
export interface Shot {
  at: string;
  show: string;
  tall: boolean;
  steps: DemoStep[];
  // The person allowed that what the steps type is sent off.
  sends?: boolean;
}

export interface DemoStop {
  // Counted from 1. 0 when it was no step.
  step: number;
  why: string;
  // Something only the person can do.
  person: boolean;
  // Something the person can allow.
  ask: boolean;
}

export interface DemoNow {
  line: string;
  part: number;
}

const toStop = (e: unknown): DemoStop =>
  typeof e === "object" && e !== null && "why" in e
    ? (e as DemoStop)
    : { step: 0, why: String(e), person: false, ask: false };

const call = <T>(name: string, args?: Record<string, unknown>) =>
  invoke<T>(name, args).catch((e: unknown) => {
    throw toStop(e);
  });

export const demoReady = () => invoke<{ eyes: boolean; open: boolean }>("demo_ready");
export const demoPlan = (at: string, show: string, tall: boolean) =>
  call<DemoStep[]>("demo_plan", { at, show, tall });
export const demoFilm = (shot: Shot) => call<string>("demo_film", { shot });
export const demoStop = () => invoke<void>("demo_stop");
export const demoOpen = (at: string) => call<void>("demo_open", { at });
export const demoClose = () => invoke<void>("demo_close");
export const onDemoNow = (heard: (now: DemoNow) => void) =>
  listen<DemoNow>("demo-now", (e) => heard(e.payload));

export type Ask = { id: string; text: string } & (
  | { kind: "site"; host: string }
  | { kind: "words"; host: string; words: string }
  | { kind: "scripts"; program: string; project: string }
);

export const asksWaiting = () => invoke<Ask[]>("asks_waiting");
export const asksAnswer = (id: string, yes: boolean) => invoke<void>("asks_answer", { id, yes });
