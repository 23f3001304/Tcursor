import * as ipc from "../../../shared/ipc/make";
import type { MakeAsk, MakeKind, MakeNow } from "../../../shared/ipc/make";
import type { Asset } from "../../../shared/ipc/graphics";
import { putAsset } from "../assets/assets";
import { store } from "./store";

export type Making = MakeKind | "model";

// What is chosen for the next one, and how far the one that is being made is. It goes on when another page
// is opened.
export interface MakeState {
  kind: Making;
  like: Pick<Asset, "id" | "name"> | null;
  now: MakeNow | null;
  error: string;
}

const state = store<MakeState>({ kind: "object", like: null, now: null, error: "" });
const set = (next: Partial<MakeState>) => state.put({ ...state.get(), ...next });

export const useMaking = state.use;
export const pickKind = (kind: Making) => set({ kind });
export const stopMaking = ipc.makeStop;

export function makeLike(a: Asset | null): void {
  if (a) set({ like: a, kind: a.made?.ask.kind ?? state.get().kind });
  else set({ like: null });
}

export async function makeAsset(ask: MakeAsk): Promise<void> {
  if (state.get().now) return;
  set({ now: { line: "Getting ready", part: 0 }, error: "" });
  let off = () => {};
  try {
    off = await ipc.onMakeNow((now) => set({ now }));
    putAsset(await ipc.makeStart(ask));
  } catch (e) {
    const said = typeof e === "string" ? e : "It could not be made. Try again.";
    set({ error: said === "Stopped." ? "" : said });
  }
  off();
  set({ now: null });
}

export function makeFrom(say: string): Promise<void> {
  const { kind, like } = state.get();
  const solid = kind === "model";
  return makeAsset({
    what: solid ? "model" : "picture",
    kind: solid ? "object" : kind,
    say,
    like: like ? [like.id] : [],
  });
}
