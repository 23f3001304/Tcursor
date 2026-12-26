// @vitest-environment jsdom
import { act } from "react";
import { createRoot, type Root } from "react-dom/client";
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import { DEFAULT_APPEARANCE } from "../../../hud/preferences/appearanceFields";
import { MenuHost } from "../../menu/MenuHost";
import { LooksList } from "./LooksList";

let app: Record<string, unknown>;
vi.mock("../../../shared/ipc", () => ({
  getSettings: () => Promise.resolve(app),
  setSettings: async (s: typeof app) => void (app = s),
}));

let root: Root, at: HTMLDivElement;
const look = (size: number) => ({
  ...DEFAULT_APPEARANCE,
  camera_only: { ...DEFAULT_APPEARANCE.camera_only, radius: size },
});
const show = (size: number) =>
  act(async () =>
    root.render(
      <MenuHost>
        <LooksList appearance={look(size)} onApply={() => {}} />
      </MenuHost>,
    ),
  );
const last = () => [...at.querySelectorAll("button")].pop()!;

beforeEach(() => {
  (globalThis as unknown as { IS_REACT_ACT_ENVIRONMENT: boolean }).IS_REACT_ACT_ENVIRONMENT = true;
  app = { ui: { theme: "dark" }, layout_presets: [], appearance: DEFAULT_APPEARANCE };
  at = document.body.appendChild(document.createElement("div"));
  root = createRoot(at);
});
afterEach(() => {
  act(() => root.unmount());
  at.remove();
});

it("keeps what was changed in the app's settings since the page opened", async () => {
  await show(5);
  app = { ...app, ui: { theme: "light" } };
  await act(async () => last().click());
  expect(app).toMatchObject({ ui: { theme: "light" }, appearance: look(5) });
});

it("offers the look for new recordings again as soon as it differs", async () => {
  await show(5);
  expect(last().textContent).toBe("Use for new recordings");
  await act(async () => last().click());
  expect([last().textContent, last().disabled]).toEqual(["New recordings start like this", true]);
  await show(8);
  expect([last().textContent, last().disabled]).toEqual(["Use for new recordings", false]);
});
