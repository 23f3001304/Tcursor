import { useState } from "react";
import { IconDots } from "@tabler/icons-react";
import type { AppearanceSettings, LayoutPreset } from "../../../hud/settings/settings";
import { Btn } from "../../controls/Controls";
import { below, useMenu } from "../../menu/MenuHost";
import { BUILTIN_PRESET, addPreset, presetNameError, removePreset, renamePreset } from "./layoutPresets";
import { LookName } from "./LookName";
import { useSavedLooks } from "./useSavedLooks";

const NEW = "new";

export function LooksList({
  appearance,
  onApply,
}: {
  appearance: AppearanceSettings;
  onApply: (a: AppearanceSettings) => void;
}) {
  const { looks, start, write } = useSavedLooks();
  const menu = useMenu();
  const [naming, setNaming] = useState<string | null>(null);
  const kept = JSON.stringify(start) === JSON.stringify(appearance);
  const done = () => setNaming(null);
  const more = (el: Element, p: LayoutPreset) =>
    menu.open(below(el), {
      title: p.name,
      hint: "",
      items: [
        { label: "Rename", run: () => setNaming(p.id) },
        { label: "Delete", bad: true, run: () => write((s) => removePreset(s, p.id)) },
      ],
    });
  return (
    <>
      <h3>Saved looks</h3>
      {[BUILTIN_PRESET, ...looks].map((p) =>
        naming === p.id ? (
          <LookName
            key={p.id}
            initial={p.name}
            check={(n) => presetNameError(n, looks, p.id)}
            onCancel={done}
            onCommit={(n) => {
              write((s) => renamePreset(s, p.id, n));
              done();
            }}
          />
        ) : (
          <div className="e-saved" key={p.id}>
            <button type="button" title={`Use ${p.name}`} onClick={() => onApply(p.appearance)}>
              {p.name}
            </button>
            {p.id !== BUILTIN_PRESET.id && (
              <Btn
                label={`More for ${p.name}`}
                icon={<IconDots size={16} />}
                onClick={(e) => more(e.currentTarget, p)}
              />
            )}
          </div>
        ),
      )}
      {naming === NEW ? (
        <LookName
          initial=""
          check={(n) => presetNameError(n, looks)}
          onCancel={done}
          onCommit={(n) => {
            write((s) => addPreset(s, n, appearance));
            done();
          }}
        />
      ) : (
        <Btn kind="soft" onClick={() => setNaming(NEW)}>
          Save this look
        </Btn>
      )}
      <Btn kind="soft" disabled={kept} onClick={() => write((s) => ({ ...s, appearance }))}>
        {kept ? "New recordings start like this" : "Use for new recordings"}
      </Btn>
    </>
  );
}
