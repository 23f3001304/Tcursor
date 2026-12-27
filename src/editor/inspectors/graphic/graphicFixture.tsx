import { act } from "react";
import { stored } from "../../../shared/art/art.fixture";
import type { Art, ArtChange } from "../../../shared/art/types";
import { look } from "../../../shared/looks/look.fixture";
import { MenuHost } from "../../menu/MenuHost";
import { editsFor } from "../../shell/shellFixture";
import { docWith, open, ops, type } from "../parts/itemFixture";

// Longer than the pause after which something typed or dragged is sent.
export const settle = () => act(async () => void (await new Promise((r) => setTimeout(r, 260))));

// The page of a ready-made graphic, or of several of the same one.
export async function show(graphic: string, over: Partial<Art> = {}, ids = ["g"]): Promise<void> {
  const looks = ids.map((id) => look(id, "graphic", 1000, 5000, { art: stored(graphic, over) }));
  const doc = docWith({ looks });
  const apply = async (op: (typeof ops)[number]) => (ops.push(op), doc);
  open(
    { looks },
    ids,
    { edits: editsFor(doc, { picks: () => ids, apply, doc: () => doc, dur: () => 20_000 }) },
    MenuHost,
  );
  await act(async () => {});
}

export const sent = () => ops.map((o) => (o.op === "update_look" ? o.art! : (o as ArtChange)));
export const last = () => sent()[ops.length - 1];

export const field = (label: string) => document.querySelector<HTMLInputElement>(`[aria-label="${label}"]`)!;

export async function write(label: string, value: string): Promise<void> {
  type(field(label), value);
  await settle();
}

export const layer = (name: string) =>
  act(async () =>
    [...document.querySelectorAll<HTMLElement>(".e-act-head")]
      .find((h) => h.textContent!.startsWith(name))!
      .click(),
  );
