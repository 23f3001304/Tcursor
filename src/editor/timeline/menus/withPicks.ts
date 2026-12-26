import { pickedOf } from "../../model/selected";
import type { ShellProps } from "../../shell/shellProps";

export function withPicks(p: ShellProps, picks: string[]): ShellProps {
  const sel = picks.length === 1 ? picks[0] : null;
  return { ...p, picks: { ...p.picks, picks, sel, picked: pickedOf(p.doc, picks) } };
}
