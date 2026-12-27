import type { EditOp } from "./edit";

export type AiProposalKind =
  | "zoom"
  | "layout"
  | "spotlight"
  | "trim"
  | "cut"
  | "speed"
  | "text"
  | "blur"
  | "highlight"
  | "remove"
  | "change";

export interface AiAsk {
  text: string;
  at_ms: number;
  selected: string[];
}

export interface AiProposal {
  id: string;
  kind: AiProposalKind;
  why: string;
  at_ms: number;
  dur_ms: number;
  rect: [number, number, number, number] | null;
  ops: EditOp[];
}

export interface AiRun {
  model: string;
  vision: boolean;
  frames: number;
  elapsed_ms: number;
  proposals: AiProposal[];
  note?: string | null;
}

export type AiErrorKind = "offline" | "no_model" | "unreached" | "key" | "credit" | "stopped" | "failed";

export class AiError extends Error {
  readonly kind: AiErrorKind;
  constructor(kind: AiErrorKind, message: string) {
    super(message);
    this.name = "AiError";
    this.kind = kind;
  }
  override toString(): string {
    return this.message;
  }
}

const KINDS: readonly AiErrorKind[] = [
  "offline",
  "no_model",
  "unreached",
  "key",
  "credit",
  "stopped",
  "failed",
];

export function toAiError(e: unknown): AiError {
  if (e instanceof AiError) return e;
  if (typeof e === "object" && e !== null && "message" in e) {
    const kind = "kind" in e ? KINDS.find((k) => k === e.kind) : undefined;
    return new AiError(kind ?? "failed", String(e.message));
  }
  return new AiError("failed", String(e));
}

export const AI_NEW_ID = "$new";
