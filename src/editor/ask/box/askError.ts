import type { AiError } from "../../../shared/aiRun";

export function askError({ kind, message }: AiError): [title: string, more: string] {
  if (kind === "offline")
    return [
      "The AI on this computer is not running",
      "Start Ollama and ask again. Short requests such as “closer” or “cut the quiet parts” work without it.",
    ];
  if (kind === "no_model")
    return [
      "There is no AI model on this computer yet",
      "Install one in Ollama and ask again. Short requests such as “closer” work without it.",
    ];
  return ["That did not work", message];
}
