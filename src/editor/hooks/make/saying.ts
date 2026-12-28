import { useEffect } from "react";
import * as ipc from "../../../shared/ipc/voice";
import type { Speakers } from "../../../shared/ipc/voice";
import type { MakeNow } from "../../../shared/ipc/make";
import { paragraphs } from "../../../shared/sound/speech";
import type { Say, Speech } from "../../../shared/sound/types";
import { store } from "./store";

// What is typed and picked for the next one, and how far the one that is being said is. It goes on when another
// page is opened.
export interface SayState {
  next: Say;
  now: MakeNow | null;
  error: string;
}

const state = store<SayState>({ next: { say: "" }, now: null, error: "" });
const speakers = store<{ who: Speakers | null; error: string }>({ who: null, error: "" });
const set = (next: Partial<SayState>) => state.put({ ...state.get(), ...next });

export const useSaying = state.use;
export const write = (change: Partial<Say>) => set({ next: { ...state.get().next, ...change }, error: "" });
export const complain = (error: string) => set({ error });
export const stopSaying = ipc.voiceStop;

export const loadSpeakers = () =>
  ipc.voiceList().then(
    (who) => speakers.put({ who, error: "" }),
    (e) => speakers.put({ who: null, error: String(e) }),
  );

export function useSpeakers() {
  useEffect(() => void loadSpeakers(), []);
  return speakers.use();
}

// Says each paragraph, one after another. Nothing comes back when it was stopped or did not work.
export async function sayAll(folder: string, of: Say): Promise<Speech[]> {
  const texts = paragraphs(of.say);
  if (state.get().now || !texts.length) return [];
  const out: Speech[] = [];
  set({ now: { line: "Getting ready", part: 0 }, error: "" });
  const off = await ipc.onVoiceNow((now) =>
    set({ now: { line: now.line, part: (out.length + now.part) / texts.length } }),
  );
  try {
    for (const say of texts) out.push(await ipc.voiceSay(folder, { ...of, say }));
  } catch (e) {
    const said = typeof e === "string" ? e : "It could not be said. Try again.";
    set({ error: said === "Stopped." ? "" : said });
    out.length = 0;
  }
  off();
  set({ now: null });
  return out;
}
