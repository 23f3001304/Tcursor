// @vitest-environment jsdom
import { act } from "react";
import { createRoot, type Root } from "react-dom/client";
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import type { Notice } from "../../stage/StageNotice";

let lost = false;
const asked: string[] = [];
vi.mock("../../../shared/ipc", () => ({
  editLost: async (folder: string) => {
    asked.push(folder);
    return lost;
  },
}));

import { useLostEdits } from "./useLostEdits";

let root: Root;
let notice: Notice | null = null;
const setNotice = (n: Notice | null) => void (notice = n);
const Harness = ({ opened }: { opened: boolean }) => {
  useLostEdits("C:/rec", opened, setNotice);
  return null;
};
const show = (opened: boolean) => act(async () => root.render(<Harness opened={opened} />));

beforeEach(() => {
  (globalThis as unknown as { IS_REACT_ACT_ENVIRONMENT: boolean }).IS_REACT_ACT_ENVIRONMENT = true;
  root = createRoot(document.createElement("div"));
  notice = null;
  asked.length = 0;
});
afterEach(() => act(() => root.unmount()));

it("says that broken edits were left out, and goes on when that was read", async () => {
  lost = true;
  await show(false);
  expect(asked).toEqual([]);
  await show(true);
  expect(notice).toMatchObject({ title: "Your edits could not be read", button: "Continue" });
  notice!.onRetry();
  expect(notice).toBeNull();
});

it("says nothing when the edits were read", async () => {
  lost = false;
  await show(true);
  expect([asked, notice]).toEqual([["C:/rec"], null]);
});
