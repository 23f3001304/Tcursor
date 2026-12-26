import { describe, expect, it, vi } from "vitest";
import { AiError, toAiError } from "./aiRun";
import { aiPropose } from "./ipc";

const invoke = vi.hoisted(() => vi.fn());
vi.mock("@tauri-apps/api/core", () => ({ invoke, convertFileSrc: (s: string) => s }));

describe("toAiError", () => {
  it("keeps the kind Rust sent, so no AI can be told from it failed", () => {
    expect(toAiError({ kind: "offline", message: "The AI is not running." })).toMatchObject({
      kind: "offline",
      message: "The AI is not running.",
    });
    expect(toAiError({ kind: "no_model", message: "x" }).kind).toBe("no_model");
  });

  it("calls anything it does not know a failure and still has words for it", () => {
    expect(toAiError({ kind: "new_one", message: "hm" })).toMatchObject({ kind: "failed", message: "hm" });
    expect(toAiError("missing key folder")).toMatchObject({ kind: "failed", message: "missing key folder" });
  });

  it("prints as its message alone", () => {
    expect(String(new AiError("failed", "Try again."))).toBe("Try again.");
  });
});

describe("aiPropose", () => {
  it("sends the ask as Rust names it and turns a refusal into an AiError", async () => {
    const ask = { text: "add a title", at_ms: 1200, selected: ["z0"] };
    invoke.mockResolvedValueOnce({ proposals: [], note: null });
    await aiPropose("C:/take", undefined, ask);
    expect(invoke).toHaveBeenCalledWith("ai_propose", { folder: "C:/take", model: undefined, ask });
    invoke.mockRejectedValueOnce({ kind: "no_model", message: "Pick a model." });
    await expect(aiPropose("C:/take")).rejects.toMatchObject({ kind: "no_model" });
  });
});
