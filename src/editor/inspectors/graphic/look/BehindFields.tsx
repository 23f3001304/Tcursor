import type { Behind } from "../../../../shared/art/types";
import { HOLDS } from "../../free/model/options";
import { Choice } from "../../free/parts/Choice";
import { Share } from "../../free/parts/Share";
import type { GraphicProps } from "../parts/props";
import { ToneField } from "./ToneField";

type Kind = "none" | "colour" | "dim";

const KINDS: { value: Kind; label: string; title: string }[] = [
  { value: "none", label: "Nothing", title: "The picture stays as it is" },
  { value: "colour", label: "Colour", title: "A flat colour in front of the picture" },
  { value: "dim", label: "Dim", title: "The picture gets darker and softer" },
];
const FIRST_DARK = 0.5;
const FIRST_SOFT = 0.5;

const kindOf = (b: Behind | undefined): Kind =>
  b?.tone && (b.much ?? 1) > 0 ? "colour" : b?.dark || b?.soft || b?.back ? "dim" : "none";

export function BehindFields({ art, send }: GraphicProps) {
  const b = art.behind;
  const kind = kindOf(b);
  const lit = b?.tone === "ground" ? 1 : 0;
  const light = b?.light ?? lit;
  const set = (behind: { [K in keyof Behind]: Behind[K] | null }) => send({ behind });
  const pick = (next: Kind) => {
    if (next === "none") return send({ behind: null });
    if (next === "colour")
      return set({ tone: b?.tone ?? "ground", much: 1, dark: null, soft: null, back: null });
    return set({ tone: null, much: null, dark: b?.dark || FIRST_DARK, soft: b?.soft || FIRST_SOFT });
  };
  return (
    <>
      <Choice label="Background" value={kind} options={KINDS} onChange={pick} />
      {kind === "colour" && (
        <>
          <ToneField
            art={art}
            label="Background colour"
            tone={b?.tone ?? null}
            usual="ground"
            choices={["ground", "card", "accent"]}
            onChange={(tone) => set({ tone })}
          />
          <Share label="How much of it" value={b?.much ?? 1} usual={1} onChange={(much) => set({ much })} />
          <Share label="Light on it" value={light} usual={lit} onChange={(next) => set({ light: next })} />
        </>
      )}
      {kind === "dim" && (
        <>
          <Share label="Dim the picture" value={b?.dark ?? 0} onChange={(dark) => set({ dark })} />
          <Share label="Blur the picture" value={b?.soft ?? 0} onChange={(soft) => set({ soft })} />
        </>
      )}
      <Choice
        label="Lies on"
        value={art.hold ?? "picture"}
        options={HOLDS}
        onChange={(hold) => send({ hold })}
      />
    </>
  );
}
