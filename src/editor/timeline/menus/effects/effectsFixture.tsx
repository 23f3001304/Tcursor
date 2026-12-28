import { vi } from "vitest";
import type { EditDoc, EditOp } from "../../../../shared/edit";
import { isRow, type MenuItem, type MenuRow } from "../../../menu/types";
import { DOC, editsFor, NO_PICKS, shellProps } from "../../../shell/shellFixture";
import type { ShellProps } from "../../../shell/shellProps";
import { withPicks } from "../withPicks";

export const DUR = 20_000;
export const ops: EditOp[] = [];
export const openSection = vi.fn();
export const onSeek = vi.fn();
export const pick = vi.fn();
export const clip = (id: string, a: number, b: number) => ({
  id,
  src_in_ms: a,
  src_out_ms: b,
  transition_in_ms: 0,
});

export function props(over: Partial<EditDoc> = {}, ids: string[] = []): ShellProps {
  const doc = { ...DOC, zooms: [], ...over } as EditDoc;
  const edits = editsFor(doc, {
    apply: async (op) => {
      ops.push(op);
      return doc;
    },
    dur: () => DUR,
    picks: () => ids,
  });
  const p = shellProps({ doc, edits, dur: DUR, onSeek, picks: { ...NO_PICKS, openSection, pick } });
  return ids.length ? withPicks(p, ids) : p;
}
export const rowOf = (items: readonly MenuItem[], label: string): MenuRow =>
  items.filter(isRow).find((r) => r.label === label)!;
export const names = (items: readonly MenuItem[] = []) => items.filter(isRow).map((r) => r.label);
export const done = () => new Promise((r) => setTimeout(r));

export const forget = () => {
  ops.length = 0;
  [openSection, onSeek, pick].forEach((f) => f.mockClear());
};
