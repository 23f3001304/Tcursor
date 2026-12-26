import type { WhisperModelDto } from "../../../shared/ipc";

export type Phase = "idle" | "downloading" | "decoding" | "transcribing";

const megabytes = (bytes: number) => `${Math.round(bytes / 1_048_576)} MB`;

const DOING: Record<Exclude<Phase, "idle">, string> = {
  downloading: "Downloading",
  decoding: "Reading the sound",
  transcribing: "Listening",
};

export const doing = (phase: Phase): string | null => (phase === "idle" ? null : DOING[phase]);

export const firstTimeNote = (model: WhisperModelDto | undefined): string | null =>
  !model || model.installed ? null : `The first time, it downloads ${megabytes(model.bytes)}.`;

export const modelLabel = (m: WhisperModelDto): string =>
  m.installed ? m.label : `${m.label}, ${megabytes(m.bytes)} to download`;

export const LANGUAGES = [
  { value: "en", label: "English" },
  { value: "auto", label: "Work it out" },
];
