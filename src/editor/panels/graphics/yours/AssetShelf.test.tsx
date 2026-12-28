// @vitest-environment jsdom
import { act } from "react";
import { createRoot, type Root } from "react-dom/client";
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import type { Asset } from "../../../../shared/ipc/graphics";
import type { MakeAsk } from "../../../../shared/ipc/make";
import { EMPTY, READY } from "../../../hooks/make/makeFixture";
import { makeLike } from "../../../hooks/make/making";
import { MenuHost } from "../../../menu/MenuHost";
import { AssetShelf } from "./AssetShelf";

const PICS = {
  get: () => undefined,
  subscribe: () => () => {},
  want: vi.fn(),
  drop: vi.fn(),
  again: vi.fn(),
};
let status = READY;
const asked: MakeAsk[] = [];
vi.mock("../../../../shared/ipc/make", async (all) => ({
  ...(await all<object>()),
  makeStatus: async () => status,
  makeStart: (ask: MakeAsk) => (asked.push(ask), new Promise(() => {})),
  onMakeNow: async () => () => {},
}));

const LOGO: Asset = {
  ...{ id: "logo-1", name: "Logo", kind: "picture", size: [100, 100], frames: 1, fps: 0 },
  ...{ parts: [], moves: [], from: "logo.png", added_ms: 0, thumb: null },
};
const ask: MakeAsk = { what: "picture", say: "a small fox", kind: "character", like: [], seed: 7 };
const FOX: Asset = { ...LOGO, id: "fox-1", name: "Fox", made: { ask, by: "FLUX.2 klein" } };

let root: Root, at: HTMLDivElement;
const items = () => [...document.querySelectorAll<HTMLButtonElement>('[role="menuitem"]')];
const menu = (name: string) =>
  act(async () => at.querySelector<HTMLButtonElement>(`[aria-label="More for ${name}"]`)!.click());
const pick = (name: string) =>
  act(async () =>
    items()
      .find((b) => b.textContent === name)!
      .click(),
  );
const show = () =>
  act(async () =>
    root.render(
      <MenuHost>
        <AssetShelf
          all={[FOX, LOGO]}
          files={{ busy: false, error: "", choose: vi.fn(), fail: vi.fn(), put: vi.fn() } as never}
          over={false}
          pics={PICS as never}
          carry={{ bind: () => ({}) } as never}
          onAdd={vi.fn()}
          openMaking={vi.fn()}
        />
      </MenuHost>,
    ),
  );

beforeEach(() => {
  (globalThis as unknown as { IS_REACT_ACT_ENVIRONMENT: boolean }).IS_REACT_ACT_ENVIRONMENT = true;
  status = READY;
  makeLike(null);
  at = document.body.appendChild(document.createElement("div"));
  root = createRoot(at);
});
afterEach(() => {
  act(() => root.unmount());
  at.remove();
});

it("offers to make things only when that is set up", async () => {
  status = EMPTY;
  await show();
  await menu("Fox");
  expect(items().map((b) => b.textContent)).toEqual(["Rename", "Remove"]);
});

it("takes something of the user's own as the look of the next one", async () => {
  await show();
  await menu("Logo");
  expect(items().map((b) => b.textContent)).toEqual(["Make one like it", "Rename", "Remove"]);
  await pick("Make one like it");
  expect(at.textContent).toContain("Like Logo");
});

it("makes another one from the same words with a new seed", async () => {
  await show();
  const row = at.querySelector<HTMLButtonElement>(".e-asset button")!;
  expect(row.title).toBe('Add Fox at the playhead. Made from "a small fox" with FLUX.2 klein');
  await menu("Fox");
  await pick("Make another");
  expect(asked).toEqual([{ ...ask, seed: undefined }]);
});
