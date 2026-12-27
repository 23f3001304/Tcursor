// @vitest-environment jsdom
import { act } from "react";
import { createRoot } from "react-dom/client";
import { expect, it, vi } from "vitest";
import { NO_PLAN, shellProps } from "../shell/shellFixture";
import { AskBox } from "./box/AskBox";
import { startAsk } from "./startAsk";

vi.mock("@tauri-apps/api/core", () => ({
  invoke: async () => Promise.reject("nobody there"),
  convertFileSrc: (s: string) => s,
}));

it("puts the beginning of a sentence into the Ask, with the caret behind it", async () => {
  (globalThis as unknown as { IS_REACT_ACT_ENVIRONMENT: boolean }).IS_REACT_ACT_ENVIRONMENT = true;
  const at = document.body.appendChild(document.createElement("div"));
  const root = createRoot(at);
  const ask = vi.fn();
  await act(async () => root.render(<AskBox p={shellProps({ ask, plan: NO_PLAN })} />));
  await act(async () => {
    startAsk("Change this graphic: ");
    await new Promise((r) => requestAnimationFrame(r));
  });
  const field = at.querySelector<HTMLInputElement>("#e-ask")!;
  expect(field.value).toBe("Change this graphic: ");
  expect(document.activeElement).toBe(field);
  expect(field.selectionStart).toBe(field.value.length);
  expect(ask).not.toHaveBeenCalled();
  act(() => root.unmount());
  startAsk("Nobody listens");
  at.remove();
});
