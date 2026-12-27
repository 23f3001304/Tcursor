import { lookOf } from "../../../../shared/made/made";
import type { On } from "../../../../shared/made/types";
import { Btn, Item, openDisclosure } from "../../../controls/Controls";
import { FORMULAS } from "../../../inspectors/made/formulas/model/keys";
import { Describe } from "../../../inspectors/parts/Describe";
import type { ShellProps } from "../../../shell/shellProps";

const BEGIN: readonly [On, string, string][] = [
  ["picture", "On the picture", "Works on all that is seen"],
  ["window", "On the window", "Works on the window, the pointer stays on top"],
  ["cut", "As a change", "Leads from one clip to the next"],
  ["space", "In space", "The window leaves its place and stands in space"],
];

const newOne = (said: string) => `Make a new effect: ${said}`;

export function MakeOwn({ p }: { p: Pick<ShellProps, "plan" | "edits"> }) {
  const begin = (on: On) => {
    openDisclosure(FORMULAS);
    void p.edits.looks.add(lookOf(on));
  };
  return (
    <Item className="e-make">
      <h3>Make your own</h3>
      <p>Say what it does and the AI writes it.</p>
      <Describe plan={p.plan} label="Describe a new effect" placeholder="Describe the effect" asks={newOne} />
      <p>Or change a simple one by hand.</p>
      <div className="e-pair" role="group" aria-label="Begin with a simple one">
        {BEGIN.map(([on, name, title]) => (
          <Btn key={on} kind="soft" title={title} onClick={() => begin(on)}>
            {name}
          </Btn>
        ))}
      </div>
    </Item>
  );
}
