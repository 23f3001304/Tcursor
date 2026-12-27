import { useState, type CSSProperties } from "react";
import { IconBookmark, IconDots } from "@tabler/icons-react";
import type { Settings, TextLook } from "../../../../hud/settings/settings";
import type { WholeWords, Words, WordsChange } from "../../../../shared/words/types";
import { whole } from "../../../../shared/words/words";
import { Btn, Segmented } from "../../../controls/Controls";
import { below, useMenu } from "../../../menu/MenuHost";
import { LookName } from "../../../panels/layout/LookName";
import { nameError } from "../../../panels/layout/named";
import { Glyph } from "../../../shell/glyphs/Glyph";
import * as looks from "./textLooks";

export interface Saved {
  all: readonly TextLook[];
  write: (change: (s: Settings) => Settings) => void;
}

function inkOf(words: WordsChange): CSSProperties {
  const { ink, face } = whole({ ...(words as Words), text: "" });
  const run = ink.tones.length > 1 ? ink.tones.join(", ") : `${ink.tones[0]}, ${ink.tones[0]}`;
  const base = { fontWeight: face.weight, backgroundImage: `linear-gradient(${run})` };
  return ink.hollow ? { WebkitTextStroke: `1px ${ink.tones[0]}`, color: "transparent" } : base;
}

const Face = ({ of }: { of: TextLook }) =>
  looks.hasLook(of) ? (
    <span className="e-aa e-own-aa" aria-hidden>
      <b style={inkOf(of.words)}>Aa</b>
    </span>
  ) : (
    <span className="e-aa e-own-aa" aria-hidden>
      <Glyph of="movement" size={16} />
    </span>
  );

export function SavedTexts({
  saved,
  has,
  onUse,
}: {
  saved: Saved;
  has: (t: TextLook) => boolean;
  onUse: (words: WordsChange) => void;
}) {
  const menu = useMenu();
  const [naming, setNaming] = useState<string | null>(null);
  const mine = saved.all.filter(has);
  if (!mine.length) return null;
  const more = (el: Element, t: TextLook) =>
    menu.open(below(el), {
      title: t.name,
      hint: "",
      items: [
        { label: "Rename", run: () => setNaming(t.id) },
        { label: "Delete", bad: true, run: () => saved.write((s) => looks.removeTextLook(s, t.id)) },
      ],
    });
  return (
    <div className="e-shelf" role="group" aria-label="Yours">
      <span className="e-shelf-name">Yours</span>
      {mine.map((t) =>
        naming === t.id ? (
          <LookName
            key={t.id}
            initial={t.name}
            check={(n) => nameError(n, saved.all, t.id)}
            onCancel={() => setNaming(null)}
            onCommit={(n) => {
              saved.write((s) => looks.renameTextLook(s, t.id, n));
              setNaming(null);
            }}
          />
        ) : (
          <div className="e-saved e-saved-text" key={t.id}>
            <button type="button" title={`Use ${t.name}: ${looks.saysOf(t)}`} onClick={() => onUse(t.words)}>
              <Face of={t} />
              <span>{t.name}</span>
            </button>
            <Btn
              label={`More for ${t.name}`}
              icon={<IconDots size={16} />}
              onClick={(e) => more(e.currentTarget, t)}
            />
          </div>
        ),
      )}
      <span className="e-shelf-name">Ready-made</span>
    </div>
  );
}

export function SaveText({ w, first, saved }: { w: WholeWords; first: looks.Keep; saved: Saved }) {
  const [open, setOpen] = useState(false);
  const [keep, setKeep] = useState(first);
  if (!open)
    return (
      <Btn kind="soft" icon={<IconBookmark size={15} stroke={1.8} />} onClick={() => setOpen(true)}>
        {first === "motion" ? "Save this motion" : "Save this look"}
      </Btn>
    );
  return (
    <>
      <Segmented value={keep} options={looks.KEEPS} onChange={setKeep} ariaLabel="What to save" />
      <LookName
        initial=""
        check={(n) => nameError(n, saved.all)}
        onCancel={() => setOpen(false)}
        onCommit={(n) => {
          saved.write((s) => looks.addTextLook(s, n, looks.kept(w, keep)));
          setOpen(false);
        }}
      />
    </>
  );
}
