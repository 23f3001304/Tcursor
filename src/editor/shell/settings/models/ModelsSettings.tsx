import { useState } from "react";
import { open as ask } from "@tauri-apps/plugin-dialog";
import { Btn } from "../../../controls/Controls";
import { moveModels, stopModel, useFar, useModels } from "../../../hooks/models/models";
import { Doing } from "../../../panels/captions/Doing";
import { Glyph } from "../../glyphs/Glyph";
import { GROUPS, NAMES, gb, size } from "./copy";
import { ModelRow } from "./ModelRow";

// Everything TCursor can download, on one page: what it is for, whether it is there, and where it lies.
export function ModelsSettings() {
  const all = useModels();
  const far = useFar();
  const [why, setWhy] = useState("");
  if (!all) return null;

  const { packs, folder, free, card, moving } = all;
  const used = packs.reduce((sum, p) => sum + p.have, 0);
  const busy = packs.some((p) => p.state === "fetching" || p.state === "waiting");
  const move = async () => {
    setWhy("");
    const to = await ask({ directory: true, title: "Choose where the models lie" }).catch(() => null);
    if (typeof to === "string") moveModels(to).catch((e: unknown) => setWhy(String(e)));
  };
  return (
    <>
      <p className="e-models-say">
        All of this is optional. You can record, edit and export without any of it. What you download works on
        this computer and sends nothing away.
      </p>
      {GROUPS.map((g) => (
        <section className="e-model" key={g.title} aria-label={g.title}>
          <span className={`e-tile t-${g.tile} lit`}>
            <Glyph of={g.tile} size={22} />
          </span>
          <div>
            <h3>{g.title}</h3>
            <p>{g.say}</p>
            {g.of.map((key) => (
              <ModelRow key={key} of={key} name={g.of.length > 1 ? NAMES[key].name : undefined} />
            ))}
          </div>
        </section>
      ))}
      <section className="e-group" aria-label="Where it lies">
        <h3>Where it lies</h3>
        {moving ? (
          <div className="e-model-now">
            <Doing label="Moving" pct={(far?.key === "folder" ? far.far : 0) * 100} />
            <Btn kind="soft" onClick={() => void stopModel("folder")}>
              Stop
            </Btn>
          </div>
        ) : (
          <div className="e-model-now">
            <span className="e-model-path" title={folder}>
              {folder}
            </span>
            <Btn kind="soft" disabled={busy} onClick={() => void move()}>
              Move
            </Btn>
          </div>
        )}
        <p>
          {[
            used > 0 && `Models take ${size(used)}.`,
            free !== null && `${size(free)} are free on this disk.`,
            card &&
              `Your graphics card has ${gb(card.free)} of ${gb(card.all)} free, and TCursor never takes all of it.`,
          ]
            .filter(Boolean)
            .join(" ")}
        </p>
        {(why || all.why) && (
          <p className="e-err" role="alert">
            {why || all.why}
          </p>
        )}
      </section>
    </>
  );
}
