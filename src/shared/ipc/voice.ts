import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import type { Say, Speech } from "../sound/types";
import type { MakeNow } from "./make";

export interface Voice {
  name: string;
  // What it is like, in a few words.
  about: string;
  // Empty when it speaks every language.
  language: string;
  // Whether it understands in words how something is to be said.
  told: boolean;
}

export interface Speakers {
  // Who speaks, such as "Windows".
  by: string;
  voices: Voice[];
  usual: string;
}

export const voiceList = () => invoke<Speakers>("voice_list");
export const voiceSay = (folder: string, of: Say) => invoke<Speech>("voice_say", { folder, of });
export const voiceStop = () => invoke<void>("voice_stop");
// The bytes of a WAV file. It is made once and kept.
export const voiceSample = (voice: string) => invoke<ArrayBuffer>("voice_sample", { voice });
export const onVoiceNow = (heard: (now: MakeNow) => void) =>
  listen<MakeNow>("voice-now", (e) => heard(e.payload));
