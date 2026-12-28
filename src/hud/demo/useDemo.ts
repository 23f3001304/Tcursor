import { useEffect, useRef, useState } from "react";
import {
  demoClose,
  demoFilm,
  demoOpen,
  demoPlan,
  demoReady,
  demoStop,
  onDemoNow,
  type DemoNow,
  type DemoStep,
  type DemoStop,
} from "../../shared/ipc/demo";

export interface Wish {
  // An address, or the id of a window.
  at: string;
  window: boolean;
  show: string;
  tall: boolean;
  steps: DemoStep[];
}

const EMPTY: Wish = { at: "", window: false, show: "", tall: false, steps: [] };
// Kept while TCursor runs, so that a look at another page or into the editor loses nothing.
let last: Wish = EMPTY;

const STOPPED = "Stopped.";

export function useDemo(onDone: (folder: string) => Promise<void>) {
  const [wish, setWish] = useState(last);
  const [doing, setDoing] = useState<"plan" | "film" | null>(null);
  const [now, setNow] = useState<DemoNow>({ line: "", part: 0 });
  const [stop, setStop] = useState<DemoStop | null>(null);
  const [ready, setReady] = useState({ eyes: true, open: false });
  const busy = useRef(false);

  const change = (patch: Partial<Wish>) => {
    last = { ...last, ...patch };
    setWish(last);
    setStop(null);
  };
  const look = () => demoReady().then(setReady, () => {});

  useEffect(() => {
    void look();
    const off = onDemoNow(setNow);
    return () => {
      void off.then((f) => f());
      if (busy.current) void demoStop();
    };
  }, []);

  const run = async (what: "plan" | "film", work: () => Promise<void>) => {
    if (busy.current) return;
    busy.current = true;
    setDoing(what);
    setStop(null);
    setNow({ line: "", part: 0 });
    try {
      await work();
    } catch (e) {
      const s = e as DemoStop;
      if (s.why !== STOPPED) setStop(s);
    } finally {
      busy.current = false;
      setDoing(null);
      void look();
    }
  };

  const { at, show, tall, steps } = wish;
  const film = (sends: boolean) =>
    run("film", async () => onDone(await demoFilm({ at: at.trim(), show, tall, steps, sends })));
  return {
    wish,
    change,
    doing,
    now,
    stop,
    ready,
    plan: () => run("plan", async () => change({ steps: await demoPlan(at.trim(), show, tall) })),
    film: () => film(false),
    // Sends what the steps type. Counts for this one film.
    allow: () => film(true),
    halt: () => void demoStop(),
    open: () => run("plan", () => demoOpen(at.trim())),
    close: () => void demoClose().then(look),
  };
}
