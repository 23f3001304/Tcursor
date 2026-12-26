import type { EditOp } from "../../../../shared/edit";
import type { Picked, SelectedClip } from "../../../model/selected";
import type { ShellProps } from "../../../shell/shellProps";
import { oneOp } from "../../model/blockOps";
import type { Choice } from "../parts";

type HitOf<K extends SelectedClip["kind"]> = Extract<SelectedClip, { kind: K }>;

export const setter =
  (p: ShellProps, hits: Picked["hits"]) =>
  <K extends SelectedClip["kind"]>(kind: K, make: (h: HitOf<K>) => EditOp | EditOp[]): void =>
    void p.edits.run(oneOp(hits.filter((h): h is HitOf<K> => h.kind === kind).flatMap(make)));

type Named<T> = readonly { value: T; label: string }[];
export const pairs = <T>(all: Named<T>): Choice<T>[] => all.map((o) => [o.label, o.value] as const);
export const labelOf = <T>(all: Named<T>, v: T | null) => all.find((o) => o.value === v)?.label;
