import { useCallback, useEffect, useRef, useState } from "react";
import { trySound, type Trial as Sound } from "../../../shared/ipc";
import { voiceSample } from "../../../shared/ipc/voice";

// A sound, or a voice that says a sentence.
export type Trial = Sound | { voice: string };
const bytesOf = (t: Trial) => ("voice" in t ? voiceSample(t.voice) : trySound(t));

// `secs` is missing while the sound is still being made.
export interface Heard {
  key: string;
  secs?: number;
}

export interface Trials {
  now: Heard | null;
  // Plays it, or stops it when it is the one being heard.
  press: (key: string, trial: Trial) => void;
  stop: () => void;
}

// One sound to listen to at a time, before it is added. It stops when the film starts.
export function useTrial(volume: number, running: boolean): Trials {
  const [now, setNow] = useState<Heard | null>(null);
  const turn = useRef(0);
  const el = useRef<HTMLAudioElement | null>(null);
  const urls = useRef(new Map<string, string>());
  const heard = useRef(now);
  heard.current = now;
  const loud = useRef(volume);
  loud.current = volume;

  const stop = useCallback(() => {
    turn.current++;
    el.current?.pause();
    setNow(null);
  }, []);

  const press = useCallback(
    async (key: string, trial: Trial) => {
      const again = heard.current?.key === key;
      stop();
      if (again) return;
      const mine = turn.current;
      const late = () => mine !== turn.current;
      setNow({ key });
      try {
        const said = JSON.stringify(trial);
        let url = urls.current.get(said);
        if (!url) {
          url = URL.createObjectURL(new Blob([await bytesOf(trial)], { type: "audio/wav" }));
          urls.current.set(said, url);
        }
        if (late()) return;
        const a = (el.current ??= new Audio());
        a.src = url;
        a.volume = Math.max(0, Math.min(1, loud.current));
        a.onended = () => !late() && stop();
        await a.play();
        if (!late()) setNow({ key, secs: a.duration });
      } catch {
        if (!late()) stop();
      }
    },
    [stop],
  );

  useEffect(() => {
    if (running) stop();
  }, [running, stop]);
  useEffect(() => {
    const made = urls.current;
    return () => {
      turn.current++;
      el.current?.pause();
      for (const url of made.values()) URL.revokeObjectURL(url);
      made.clear();
    };
  }, []);

  return { now, press: (key, trial) => void press(key, trial), stop };
}
